import {calculator} from './witness.mjs';
import {createPool} from './pool.mjs';
import {parseProofToBytesArray, parseToBytesArray} from './wallet.mjs';
import manifest from './manifest.json' with {type:'json'};

const now = () => performance.now();
const asset = name => new URL(name, import.meta.url);
const hex = s => Uint8Array.from(s.match(/../g), pair => parseInt(pair,16));
async function checked(name, hash, t, field) {
  const start = now();
  const response = await fetch(asset(name));
  if (!response.ok) throw Error('Failed to fetch '+name);
  const bytes = new Uint8Array(await response.arrayBuffer());
  t[field] = now() - start;
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
  const hexDigest = hex(hash);
  if (!digest.every((x,i) => x === hexDigest[i])) throw Error('Mismatched '+name);
  return bytes;
}

let pool, calculate, busy = false;
async function prepare(inputs, t) {
  const start = now();
  let loading;
  if (!pool) {
    pool = createPool(Math.min(navigator.hardwareConcurrency || 1, 8));
    const circuit = checked('circuit2.wasm', manifest.circuit, t, 'circuit').then(async bytes => {
      const before = now();
      const calc = calculator(await WebAssembly.compile(bytes));
      t.builder = now() - before;
      return calc;
    });
    const [bytes, module, calc] = await Promise.all([
      checked('circuit2.wkey', manifest.wkey, t, 'key'),
      WebAssembly.compileStreaming(fetch(asset('e2e.wasm'))),
      circuit,
    ]);
    calculate = calc;
    const before = now();
    loading = pool.load(module, bytes, hex(manifest.source + manifest.vk)).then(() => {
      t.keyParse = now() - before;
      t.ready = now() - start;
    });
  }
  // Run the circuit on the page while the workers copy and parse the key.
  const make = async () => {
    const before = now();
    const witness = calculate(inputs, t);
    t.witness = now() - before;
    return witness;
  };
  const [witness] = await Promise.all([make(), loading]);
  return witness;
}

// A page owns one reusable set of workers. No inputs or witnesses are cached
// by this module. The workers' linear memories are private to the page.
export async function prove(inputs) {
  if (busy) throw Error('Proof already in progress');
  busy = true;
  const t = {circuit:0, key:0, builder:0, ready:0, keyParse:0};
  const start = now();
  try {
    const witness = await prepare(inputs, t);
    const result = await pool.prove(witness, t);
    const serialization = now();
    const proofBytes = parseProofToBytesArray(result.proof);
    const publicSignals = parseToBytesArray(result.publicSignals);
    const end = now();
    t.serialize = end - serialization;
    t.total = end - start;
    return {proofBytes, publicSignals};
  } catch (error) {
    pool?.close();
    pool = calculate = undefined;
    throw error;
  } finally {
    busy = false;
  }
}
