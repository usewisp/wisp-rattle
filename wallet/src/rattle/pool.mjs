// The proving pool of the public race page, kept alive between proofs: `count` workers share the stages of one Groth16 proof.
// Each worker holds its own copy of the proving key. Any worker error fails the proof in progress and the pool must then be
// closed and rebuilt by the caller. Browser only (the bundler emits the stage worker from the literal below).
function client(id) {
  const worker = new Worker(new URL('./prover-stage-worker.mjs', import.meta.url), { type: 'module', name: 'wisp-prover-stage-' + id });
  let pending = null, broken = false;
  const failAll = ev => { try { ev?.preventDefault?.(); } catch { /* not cancelable */ } broken = true; const p = pending; pending = null; p?.reject(new Error('stage worker failed')); };
  worker.addEventListener('error', failAll); worker.addEventListener('messageerror', failAll);
  worker.addEventListener('message', ({ data }) => { const p = pending; pending = null; if (!p) return; if (data?.error) p.reject(new Error('stage failed')); else p.resolve(data.result); });
  const call = (name, data, transfer = []) => new Promise((resolve, reject) => {
    if (broken) { reject(new Error('stage worker failed')); return; }
    if (pending) { reject(new Error('concurrent stage call')); return; }
    pending = { resolve, reject }; worker.postMessage({ name, data }, transfer);
  });
  call.end = () => { broken = true; const p = pending; pending = null; p?.reject(new Error('pool closed')); worker.terminate(); };
  return call;
}
export async function createPool(module, zkey, count) {
  const workers = Array.from({ length: count }, (_, id) => client(id)), first = workers[0];
  try { await Promise.all(workers.map((call, id) => call('init', { module, zkey, id, count }))); } catch (error) { workers.forEach(w => w.end()); throw error; }
  async function prove(witness, r, s) {
    try {
      await Promise.all(workers.map(call => call('witness', witness)));
      if (count === 1) return await first('compute', { r, s });
      const abc = [];
      await Promise.all(workers.map(async (call, id) => { for (let i = id; i < 3; i += count) abc[i] = await call('coset', i); }));
      const h = await first('makeH', abc, abc.map(v => v.buffer));
      const parts = await Promise.all(workers.map((call, id) => call('windows', h, id === count - 1 ? [h.buffer] : [])));
      // Undo striding. Each record is a tag and six 32-byte coordinates.
      const size = 193, records = new Uint8Array(parts.reduce((sum, v) => sum + v.length, 0));
      parts.forEach((v, id) => { for (let j = 0; j < v.length; j += size) records.set(v.subarray(j, j + size), id * size + j * count); });
      return await first('finish', { r, s, records }, [records.buffer]);
    } finally { await Promise.allSettled(workers.map(call => call('forget'))); }
  }
  return { count, prove, close: () => workers.forEach(w => w.end()) };
}
