// One member of the proving pool (github.com/usewisp/wisp-rattle, race/): holds the compiled prover, the proving key and, for
// the length of one proof, the witness. The stages are the ones the public race page runs: cosets, H, windows, finish.
import { Prover } from './prover.mjs';
let p, id, count, witnessLength = 0;
const actions = {
  init(data) { ({ id, count } = data); p = new Prover(data.module); p.put(0, data.zkey); },
  witness(bytes) { witnessLength = bytes.length; p.put(1, bytes); p.prepare(); },
  forget() { if (witnessLength) p.put(1, new Uint8Array(witnessLength)); witnessLength = 0; },   // overwrite the witness slot between proofs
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
    const buffers = result instanceof Uint8Array ? [result.buffer] : result ? [result.proof.buffer, result.publicSignals.buffer] : [];
    self.postMessage({ result }, buffers);
  } catch { self.postMessage({ error: true }); }
});
