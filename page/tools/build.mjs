import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdirSync, readFileSync, readdirSync, writeFileSync} from 'node:fs';
import {reference} from './reference.mjs';
import {dirname, join} from 'node:path';

const root = join(import.meta.dirname, '..');
const dist = join(root, 'dist');
const ui = join(root, '../../race-ui');
const snark = dirname(reference('snarkjs'));
const release = 'wasm/target/wasm32-unknown-unknown/release';
const sha = data => createHash('sha256').update(data).digest('hex');
const files = new Map();
function copy(dir, names) {
  for (const name of names) files.set(name, readFileSync(join(dir, name)));
}

copy(ui, ['race.css', 'wordmark.svg', 'mark.svg', 'host-grotesk.woff2', 'geist-mono.woff2']);
copy(join(root, 'page'), ['index.html', 'boot.js', 'site.css', 'ui.js', 'config.js', 'download.js']);
copy(join(root, '../../ref'), ['circuit2.wasm', 'circuit2.zkey']);
copy(join(root, '../groth16/wasm'), ['prover.mjs']);
// Rust panic locations in the supplied releases include the checkout path.
// Keep all data offsets and string lengths intact while making locations relative.
function releaseModule(lane, name) {
  const data = readFileSync(join(root, '..', lane, release, name));
  const prefix = Buffer.from(join(root, '..') + '/');
  for (let pos = data.indexOf(prefix); pos !== -1; pos = data.indexOf(prefix, pos + prefix.length)) {
    assert.equal(data.toString('utf8', pos + prefix.length, pos + prefix.length + lane.length), lane);
    data.write('./'.padStart(prefix.length), pos);
  }
  assert(!data.includes('/home/'), 'Unexpected absolute source location');
  assert(WebAssembly.validate(data));
  return data;
}
files.set('prover.wasm', releaseModule('groth16', 'wisp_wasm.wasm'));
files.set('poseidon.wasm', releaseModule('poseidon', 'wisp_poseidon_wasm.wasm'));
const sizes = {};
for (const [name, bytes] of files) {
  if (/\.(wasm|zkey)$/.test(name)) sizes[name] = bytes.length;
}
files.set('sizes.js', 'export const sizes = ' + JSON.stringify(sizes) + ';\n');

// Only replace the engine's download helper. Keep the worker, proof and verifier paths intact.
const engine = readFileSync(join(root, '../race/race.js'), 'utf8');
const fetchHelper = /^async function bytes\(url\) \{[^]*?^\}/m;
assert.match(engine, fetchHelper);
files.set('race.js', engine.replace(fetchHelper, "import {bytes} from './download.js';"));

// snarkjs 0.7.6 embeds two copies of the same classic ffjavascript worker.
// Pin the input so changes to the minifier or escaping require explicit review.
const original = readFileSync(join(snark, 'snarkjs.min.js'), 'utf8');
assert.equal(sha(original), '3f61bbd9ac0a10173902eaef65b510fa4e9a2c057f759c7f18a6d0446b20fd06');
const factory = /let (\w+);const (\w+)='(\(function thread\(self\).*?)';if\(globalThis\?\.Blob\).*?\.btoa\(\2\);/g;
const matches = [...original.matchAll(factory)];
assert.equal(matches.length, 2);
const worker = matches[0][3];
assert.equal(worker, matches[1][3]);
assert.doesNotMatch(worker, /\\[^n]/);
const notice = '/* snarkjs 0.7.6 and ffjavascript, GPLv3. Local worker packaging and error reporting. See COPYING. */\n';
files.set('COPYING', readFileSync(join(snark, '../COPYING')));
files.set('snark-worker.js', notice + worker.replaceAll('\\n', '\n') + `;
self.addEventListener('unhandledrejection', event => {
  throw event.reason;
});
`);
// The stock worker pool only listens for messages and can hang on a worker failure.
let bundle = original.replace(factory, '');
for (const [, variable] of matches) {
  bundle = bundle.replace('new Worker(' + variable + ')', 'startSnarkWorker()');
}
assert.doesNotMatch(bundle, /new Worker|createObjectURL|new Blob|data:application\/javascript/);
files.set('snarkjs.min.js', notice + bundle + `
function startSnarkWorker() {
  const worker = new Worker('./snark-worker.js');
  worker.addEventListener('error', event => {
    window.dispatchEvent(new CustomEvent('race:error', {detail: event.message || 'Worker download failed'}));
  });
  return worker;
}
export default snarkjs;
`);

mkdirSync(dist, {recursive: true});
for (const name of readdirSync(dist)) assert(files.has(name), 'Unexpected dist file ' + name);
for (const [name, data] of files) {
  if (/\.m?js$/.test(name)) assert.doesNotMatch(String(data), /\beval\s*\(|\bnew\s+Function\b/);
  writeFileSync(join(dist, name), data);
}
const manifest = readdirSync(dist).sort().map(name => {
  const data = readFileSync(join(dist, name));
  return {name, bytes: data.length, sha256: sha(data)};
});
console.log(JSON.stringify({bytes: manifest.reduce((sum, f) => sum + f.bytes, 0), files: manifest}, null, 2));
