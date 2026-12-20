// The new Groth16 prover (github.com/usewisp/wisp-rattle, groth16/) for the SDK's prove(). Reached only through
// src/wisp-prover-dispatch.mjs. What wispProve() guarantees before it returns anything:
//   1. the prover binary and the verification key are the approved ones (pinned SHA-256 of each);
//   2. the seven public signals it returns are the ones in the witness the circuit itself computed from the caller's inputs
//      (read from the witness here, not taken from the prover), in canonical decimal form;
//   3. snarkjs's verifier accepts the proof for exactly those signals under the approved key.
// Otherwise it throws an error with a short code and the dispatcher falls back to the SDK's own prover.
// Witness generation is unchanged (snarkjs runs the circuit). In a browser the proof is computed by a pool of stage workers
// (src/rattle/pool.mjs, the public race page's algorithm) sized by POOL_WORKERS; in Node (tests) by one WebAssembly instance.
import { wtns, groth16, zKey } from 'snarkjs';
import { utils, buildBn128 } from 'ffjavascript';
import { Prover } from './rattle/prover.mjs';
import { fail } from './prover-policy.mjs';

export const PROVER_WASM_SHA256 = '1e5c596f95d3ab1b6078990b52ceef96d95f4d764c1bf4296abbf1c1a6f2dd46';
export const APPROVED_VK_SHA256 = '42d87f4050a5c34d6aece08c16b329ec2351dc70376dc1f81efad1901171d6b9';   // circuit2, canonical JSON (sorted keys)
const N_PUBLIC = 7;
// Each stage worker holds its own copy of the 16 MB key and about 45 MB of working memory: four is the ceiling until phones are measured.
export const POOL_WORKERS = () => Math.max(1, Math.min(4, globalThis.navigator?.hardwareConcurrency || 1));
const PRIME = 21888242871839275222246405745257275088548364400416034343698204186575808495617n;
const decoder = new TextDecoder();
const node = typeof process !== 'undefined' && !!process.versions?.node && typeof window === 'undefined';   // also true inside the Node Web Worker shim

function blinder() {
  for (;;) {
    const bytes = crypto.getRandomValues(new Uint8Array(32));
    bytes[0] &= 63;
    if (bytes.reduce((n, b) => (n << 8n) + BigInt(b), 0n) < PRIME) return bytes.reverse();
  }
}
async function read(location, code) {
  try {
    if (node) return new Uint8Array(await (await import('node:fs/promises')).readFile(location));
    const response = await fetch(location);
    if (!response.ok) throw 0;
    return new Uint8Array(await response.arrayBuffer());
  } catch { throw fail(code); }
}
const sha256 = async bytes => Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256', bytes)), b => b.toString(16).padStart(2, '0')).join('');
const stable = o => Array.isArray(o) ? '[' + o.map(stable).join(',') + ']' : o && typeof o === 'object' ? '{' + Object.keys(o).sort().map(k => JSON.stringify(k) + ':' + stable(o[k])).join(',') + '}' : JSON.stringify(o);
const moduleLocation = () => node ? new URL('./rattle/prover.wasm', import.meta.url).pathname : new URL('./rattle/prover.wasm', import.meta.url).href;

// The first `count` public values of a snarkjs .wtns file (witness entries 1..count), as canonical decimal strings.
export function witnessPublics(data, count = N_PUBLIC) {
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  if (data.length < 12 || view.getUint32(0, true) !== 0x736e7477 || view.getUint32(4, true) !== 2) throw fail('witness-format');
  let at = 12, n8 = 0, total = 0, values = -1;
  for (let s = 0, sections = view.getUint32(8, true); s < sections; s++) {
    if (at + 12 > data.length) throw fail('witness-format');
    const id = view.getUint32(at, true), size = Number(view.getBigUint64(at + 4, true)); at += 12;
    if (at + size > data.length) throw fail('witness-format');
    if (id === 1) { n8 = view.getUint32(at, true); total = view.getUint32(at + 4 + n8, true); }
    if (id === 2) values = at;
    at += size;
  }
  if (n8 !== 32 || values < 0 || total <= count) throw fail('witness-format');
  const out = [];
  for (let i = 1; i <= count; i++) {
    let v = 0n; for (let b = 31; b >= 0; b--) v = (v << 8n) + BigInt(data[values + i * 32 + b]);
    if (v >= PRIME) throw fail('witness-range');
    out.push(v.toString());
  }
  return out;
}

let loading = null; // one key per process: Promise<{ base, zkey, module, verificationKey }>
const drop = key => { try { key?.pool?.close(); } catch { /* gone */ } if (key) key.pool = null; };
function forgetKey(key) { drop(key); if (loading?.base === key?.base) loading = null; }   // the next proof loads and checks everything again
function load(keyBasePath) {
  if (loading?.base === keyBasePath) return loading.promise;
  if (loading) loading.promise.then(drop, () => {});   // a different key: the previous pool is closed, never just dereferenced
  const promise = (async () => {
    const [zkey, wasm] = await Promise.all([read(`${keyBasePath}.zkey`, 'key-load'), read(moduleLocation(), 'prover-load')]);
    if (await sha256(wasm) !== PROVER_WASM_SHA256) throw fail('prover-identity');
    let verificationKey;
    // Key export and verification use one single-thread curve owned here, so nothing in this path depends on snarkjs starting
    // its own pool of workers (review r1 §3, r2 §1.6).
    try { if (!globalThis.curve_bn128) globalThis.curve_bn128 = await buildBn128(true); verificationKey = await zKey.exportVerificationKey(zkey); } catch { throw fail('key-export'); }
    if (verificationKey.nPublic !== N_PUBLIC || await sha256(new TextEncoder().encode(stable(verificationKey))) !== APPROVED_VK_SHA256) throw fail('key-identity');
    let module; try { module = await WebAssembly.compile(wasm); } catch { throw fail('prover-compile'); }
    let pool = null, poolFailed = false;
    if (!node && typeof Worker === 'function' && POOL_WORKERS() > 1) { try { pool = await (await import('./rattle/pool.mjs')).createPool(module, zkey, POOL_WORKERS()); } catch { pool = null; poolFailed = true; } }   // no pool: one instance, and say so
    return { base: keyBasePath, zkey, module, verificationKey, pool, poolFailed };
  })();
  loading = { base: keyBasePath, promise }; promise.catch(() => { if (loading?.promise === promise) loading = null; });
  return promise;
}

export async function wispProve(input, keyBasePath, timings = {}) {
  const t0 = performance.now();
  const key = await load(keyBasePath);
  const t1 = performance.now();
  const witness = { type: 'mem' };
  let prover, proof, publicSignals, expected, t2, workers = 1;
  try {
    try { await wtns.calculate(utils.stringifyBigInts(input), `${keyBasePath}.wasm`, witness); } catch { throw fail('witness'); }
    t2 = performance.now();
    expected = witnessPublics(witness.data);
    let out;
    if (key.pool) {
      const pool = key.pool; workers = pool.count;
      try { out = await pool.prove(witness.data, blinder(), blinder()); }
      catch { forgetKey(key); throw fail('prove'); }   // a failed pool is never reused
      if (!pool.alive()) forgetKey(key);                // it could not show its cleanup: it has been terminated; this proof is still checked below
    } else { prover = new Prover(key.module); out = prover.prove(key.zkey, witness.data, blinder(), blinder()); }
    proof = JSON.parse(decoder.decode(out.proof)); publicSignals = JSON.parse(decoder.decode(out.publicSignals));
  } catch (error) { throw error?.code ? error : fail('prove'); }
  finally {   // the witness and the prover's memory hold the note secrets: clear our copies
    witness.data?.fill?.(0);
    try { if (prover) new Uint8Array(prover.api.memory.buffer).fill(0); } catch { /* memory already detached */ }
  }
  const t3 = performance.now();
  // A wrong answer is never retried in the environment that produced it: the pool and the loaded key go with it.
  if (!Array.isArray(publicSignals) || publicSignals.length !== N_PUBLIC || publicSignals.some((v, i) => v !== expected[i])) { forgetKey(key); throw fail('signals-mismatch'); }
  let ok = false; try { ok = await groth16.verify(key.verificationKey, expected, proof); } catch { forgetKey(key); throw fail('verify-error'); }
  if (!ok) { forgetKey(key); throw fail('verify-rejected'); }
  Object.assign(timings, { load: t1 - t0, witness: t2 - t1, prove: t3 - t2, verify: performance.now() - t3, workers, poolFailed: !!key.poolFailed });
  return { proof, publicSignals: expected };
}
