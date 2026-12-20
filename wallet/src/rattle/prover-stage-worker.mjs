// One member of the proving pool (github.com/usewisp/wisp-rattle, race/): holds the compiled prover, the proving key and, for
// the length of one proof, the witness. The stages are the ones the public race page runs: cosets, H, windows, finish.
// After each proof `forget` moves the proving key into a fresh WebAssembly instance and zeroes every byte of the old one's
// memory, so nothing derived from a witness survives in this worker between proofs.
import { Prover } from './prover.mjs';
let p, id, count, module, keyAt = 0, keyLength = 0;
function install(key) {   // `key` may be a view of the previous instance's memory
  const next = new Prover(module), at = next.api.reserve(0, key.length);
  new Uint8Array(next.api.memory.buffer, at, key.length).set(key);
  p = next; keyAt = at; keyLength = key.length;
}
const actions = {
  init(data) { ({ id, count, module } = data); install(data.zkey); },
  witness(bytes) { p.put(1, bytes); p.prepare(); },
  forget() { const old = p.api.memory.buffer; install(new Uint8Array(old, keyAt, keyLength)); new Uint8Array(old).fill(0); return 'forgotten'; },
  compute: ({ r, s }) => p.compute(r, s),
  coset: i => p.read(p.api.coset(i)),
  makeH(abc) { abc.forEach((v, i) => p.put(4 + i, v)); return p.read(p.api.make_h()); },
  windows(h) { p.put(4, h); return p.read(p.api.windows(id, count)); },
  finish({ r, s, records }) { p.put(2, r); p.put(3, s); p.put(5, records); return p.result(p.api.finish()); },
};
self.addEventListener('message', ({ data: { name, data } }) => {
  try {
    const result = actions[name](data);
    // Prover.read returns a copy, so transferring never detaches WebAssembly memory.
    const buffers = result instanceof Uint8Array ? [result.buffer] : result?.proof ? [result.proof.buffer, result.publicSignals.buffer] : [];
    self.postMessage({ result }, buffers);
  } catch { self.postMessage({ error: true }); }
});
