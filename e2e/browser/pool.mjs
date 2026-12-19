import {Prover} from './prover.mjs';

const decoder = new TextDecoder();
const prime = 21888242871839275222246405745257275088548364400416034343698204186575808495617n;

function bigEndian(bytes) {
  return bytes.reduce((n, b) => (n << 8n) + BigInt(b), 0n);
}

function blinder() {
  for (;;) {
    const bytes = crypto.getRandomValues(new Uint8Array(32));
    bytes[0] &= 63;
    if (bigEndian(bytes) < prime) return bytes.reverse();
  }
}


// The same module runs in dedicated workers. Only the page loads snarkjs.
function workerMain() {
  let p, id, count;
  const actions = {
    async load({module, blob, ids}) {
      p = new Prover(module);
      p.put(0, new Uint8Array(await blob.arrayBuffer()));
      p.put(7, ids);
      if (!p.api.load_wkey()) throw Error('Invalid compact proving key');
    },
    witness(bytes) {
      p.put(1, bytes);
      if (!p.api.set_witness()) throw Error('Invalid witness');
    },
    stripe({table, index, stripes, h}) {
      if (h) p.put(4, h);
      return p.read(p.api.stripe(table, index, stripes)).subarray(1);
    },
    init(data) {
      ({id, count} = data);
      p = new Prover(data.module);
      p.put(0, data.zkey);

    },
    prepare(witness) { p.put(1, witness); p.prepare(); },
    compute: ({r, s}) => p.compute(r, s),
    coset: i => p.read(p.api.coset(i)),
    makeH(abc) {
      abc.forEach((v, i) => p.put(4 + i, v));
      return p.read(p.api.make_h());
    },
    windows(h) {
      p.put(4, h);
      return p.read(p.api.windows(id, count));
    },
    finish({r, s, records}) {
      p.put(2, r);
      p.put(3, s);
      p.put(5, records);
      return p.result(p.api.finish());
    },
  };
  self.onmessage = async ({data: {name, data}}) => {
    try {
      const result = await actions[name](data);
      // Prover.read returns a slice, so transferring never detaches WASM memory.
      const buffers = result instanceof Uint8Array ? [result.buffer]
        : result ? [result.proof.buffer, result.publicSignals.buffer] : [];
      self.postMessage({result}, buffers);
    } catch (error) {
      self.postMessage({error: error.message});
    }
  };
}

function workerClient(id) {
  const worker = new Worker(import.meta.url, {type: 'module', name: 'prover-' + id});
  let pending, failure;
  worker.onerror = event => {
    failure = Error(event.message || 'Could not start prover worker ' + id);
    pending?.reject(failure);
  };
  worker.onmessage = ({data: {result, error}}) => {
    if (error) pending.reject(Error(error));
    else pending.resolve(result);
    pending = null;
  };
  const call = (name, data, transfer = []) => new Promise((resolve, reject) => {
    if (failure) throw failure;
    if (pending) throw Error('Concurrent calls to worker ' + id);
    pending = {resolve, reject};
    worker.postMessage({name, data}, transfer);
  });
  call.close = () => worker.terminate();
  return call;
}

export async function pool(module, zkey, count) {
  const workers = Array.from({length: count}, (_, id) => workerClient(id));
  const first = workers[0];
  await Promise.all(workers.map((call, id) => call('init', {module, zkey, id, count})));

  async function compute(r, s) {
    if (count === 1) return first('compute', {r, s});
    const abc = [];
    await Promise.all(workers.map(async (call, id) => {
      for (let i = id; i < 3; i += count) abc[i] = await call('coset', i);
    }));
    const h = await first('makeH', abc, abc.map(v => v.buffer));
    // Clone for all but the last recipient, which can take ownership.
    const parts = await Promise.all(workers.map((call, id) =>
      call('windows', h, id === count - 1 ? [h.buffer] : [])));

    // Undo striding. Each record is a tag and six 32-byte coordinates.
    const size = 193;
    const records = new Uint8Array(parts.reduce((sum, v) => sum + v.length, 0));
    parts.forEach((v, id) => {
      for (let j = 0; j < v.length; j += size) {
        records.set(v.subarray(j, j + size), id * size + j * count);
      }
    });
    return first('finish', {r, s, records}, [r.buffer, s.buffer, records.buffer]);
  }

  return async (timing, witness) => {
    const start = performance.now();
    await Promise.all(workers.map(call => call("prepare", witness)));
    timing.parse = performance.now()-start;
    const {proof, publicSignals} = await compute(blinder(), blinder());
    return {
      proof: JSON.parse(decoder.decode(proof)),
      publicSignals: JSON.parse(decoder.decode(publicSignals)),
    };
  };
}

if (typeof window === 'undefined') workerMain();

// A work queue lets available workers start B2, C, A and B1 immediately.
// H is published after all three cosets. Workers copy it at most once.
async function schedule(workers, r, s, t) {
  const first = workers[0];
  if (workers.length === 1) return first('compute', {r, s});
  const stripes = [12, 12, 8, 5, 4];
  const parts = stripes.map(n => Array(n));
  const queue = [];
  function enqueue(table) {
    for (let index = 0; index < stripes[table]; index++) {
      queue.push({table, index, stripes: stripes[table]});
    }
  }
  for (const table of [1, 2, 3, 4]) enqueue(table);
  const start = performance.now();
  const abc = [];
  const transforms = workers.map(async (call, id) => {
    for (let i = id; i < 3; i += workers.length) abc[i] = await call('coset', i);
  });
  const ready = Promise.all(transforms).then(async () => {
    const h = await first('makeH', abc, abc.map(v => v.buffer));
    t.hReady = performance.now() - start;
    // Prioritize H ahead of the remaining short jobs.
    const tail = queue.splice(0);
    enqueue(0);
    queue.push(...tail);
    return h;
  });
  await Promise.all(workers.map(async (call, id) => {
    await transforms[id];
    if (!id) await ready;
    let hasH = false;
    for (;;) {
      if (!queue.length) await ready;
      const job = queue.shift();
      if (!job) return;
      if (job.table === 0 && !hasH) {
        job.h = await ready;
        hasH = true;
      }
      parts[job.table][job.index] = await call('stripe', job);
    }
  }));
  const size = 193;
  const records = new Uint8Array(parts.flat().reduce((a,b) => a+b.length, 0));
  let offset = 0;
  for (const group of parts) {
    group.forEach((v, id) => {
      for (let j = 0; j < v.length; j += size) {
        records.set(v.subarray(j, j+size), offset + id*size + j*group.length);
      }
    });
    offset += group.reduce((a,b) => a+b.length, 0);
  }
  return first('finish', {r, s, records}, [r.buffer, s.buffer, records.buffer]);
}

export function createPool(count) {
  const workers = Array.from({length: count}, (_, id) => workerClient(id));
  return {
    async load(module, bytes, ids) {
      const blob = new Blob([bytes]);
      await Promise.all(workers.map(call => call('load', {module, blob, ids})));
    },
    async prove(witness, t) {
      const start = performance.now();
      await Promise.all(workers.map(call => call('witness', witness)));
      const staged = performance.now();
      t.witnessParse = staged - start;
      const result = await schedule(workers, blinder(), blinder(), t);
      const proof = JSON.parse(decoder.decode(result.proof));
      const publicSignals = JSON.parse(decoder.decode(result.publicSignals));
      t.prove = performance.now() - staged;
      return {proof, publicSignals};
    },
    close() { workers.forEach(w => w.close()); },
  };
}
