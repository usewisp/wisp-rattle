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

  return async (timing,witness,fixed) => {
    const start=performance.now();
    await Promise.all(workers.map(call=>call("prepare",witness)));
    timing.parse=performance.now()-start;
    const scalar=n=>Uint8Array.from({length:32},(_,i)=>Number(n>>BigInt(i*8)&255n));
    return fixed?compute(scalar(123456789n),scalar(prime-987654321n)):compute(blinder(),blinder());
  };
}

if(typeof window==='undefined')workerMain();
