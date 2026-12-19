import {createServer} from 'node:http';
import {createReadStream, statSync} from 'node:fs';
import {createRequire} from 'node:module';
import {join, dirname, extname} from 'node:path';
import {once} from 'node:events';
import {parseArgs} from 'node:util';

const root = join(import.meta.dirname, '..');
const require = createRequire(import.meta.url);
const types = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript',
  '.mjs': 'text/javascript',
  '.wasm': 'application/wasm',
  '.zkey': 'application/octet-stream',
};

export function options() {
  const {values, positionals} = parseArgs({
    options: {isolated: {type: 'boolean', default: false}},
    allowPositionals: true,
  });
  if (positionals.length !== 2) {
    throw Error('Expected [--isolated] circuit2.wasm circuit2.zkey');
  }
  return {...values, circuit: positionals[0], zkey: positionals[1]};
}

export async function serve({circuit, zkey, isolated}) {
  const build = 'wasm/target/wasm32-unknown-unknown/release';
  const files = new Map([
    ['/index.html', join(root, 'index.html')],
    ['/style.css', join(root, 'style.css')],
    ['/race.js', join(root, 'race.js')],
    ['/ui.js', join(root, 'ui.js')],
    ['/prover.mjs', join(root, '../groth16/wasm/prover.mjs')],
    ['/prover.wasm', join(root, '../groth16', build, 'wisp_wasm.wasm')],
    ['/poseidon.wasm', join(root, '../poseidon', build, 'wisp_poseidon_wasm.wasm')],
    ['/snarkjs.min.js', join(dirname(require.resolve('snarkjs')), 'snarkjs.min.js')],
    ['/circuit2.wasm', circuit],
    ['/circuit2.zkey', zkey],
  ]);
  for (const [url, path] of files) {
    if (!statSync(path).isFile()) throw Error(`Expected a file for ${url}`);
  }

  const server = createServer((req, res) => {
    const path = req.url.split('?')[0];
    const file = files.get(path === '/' ? '/index.html' : path);
    if (!file) return res.writeHead(404).end();
    if (!['GET', 'HEAD'].includes(req.method)) return res.writeHead(405).end();
    if (isolated) {
      res.setHeader('Cross-Origin-Opener-Policy', 'same-origin');
      res.setHeader('Cross-Origin-Embedder-Policy', 'require-corp');
    }
    res.setHeader('Content-Type', types[extname(file)]);
    res.setHeader('Cache-Control', 'no-store');
    if (req.method === 'HEAD') return res.end();
    const stream = createReadStream(file);
    stream.on('error', () => res.destroy());
    res.on('close', () => stream.destroy());
    stream.pipe(res);
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  return {server, url: `http://127.0.0.1:${server.address().port}/`};
}

if (import.meta.main) {
  console.log((await serve(options())).url);
}
