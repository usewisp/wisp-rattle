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

function deposit(module) {
  const api = new WebAssembly.Instance(module).exports;
  const encoder = new TextEncoder();
  const ptr = api.buffer();
  function hash(...values) {
    // Each decimal slot is a length byte followed by ASCII digits.
    const io = new Uint8Array(api.memory.buffer, ptr, 512);
    values.forEach((value, i) => {
      io[i * 128] = value.length;
      io.set(encoder.encode(value), i * 128 + 1);
    });
    const length = api.hash_decimal(values.length);
    if (!length) throw Error('Poseidon rejected a field element');
    return decoder.decode(new Uint8Array(api.memory.buffer, ptr, length));
  }

  const random = () => bigEndian(crypto.getRandomValues(new Uint8Array(31))).toString();
  const priv = random(), pub = hash(priv);
  const mintAddress = '11111111111111111111111111111112';
  const depth = 26;
  let root = '0';
  for (let i = 0; i < depth; i++) root = hash(root, root);
  const inBlinding = [random(), random()], outBlinding = [random(), random()];
  const outAmount = ['1000000', '0'];
  const commitment = (amount, blind) => hash(amount, pub, blind, mintAddress);
  const inputNullifier = inBlinding.map(blind => {
    const c = commitment('0', blind);
    return hash(c, '0', hash(priv, c, '0'));
  });
  return {
    root, inputNullifier, mintAddress,
    outputCommitment: outAmount.map((amount, i) => commitment(amount, outBlinding[i])),
    publicAmount: outAmount[0], extDataHash: random(),
    inAmount: ['0', '0'], inPrivateKey: [priv, priv], inBlinding,
    inPathIndices: [0, 0], inPathElements: [Array(depth).fill('0'), Array(depth).fill('0')],
    outAmount, outBlinding, outPubkey: [pub, pub],
  };
}

// The same module runs in dedicated workers. Only the page loads snarkjs.
function workerMain() {
  let p, id, count;
  const actions = {
    init(data) {
      ({id, count} = data);
      p = new Prover(data.module);
      p.put(0, data.zkey);
      p.put(1, data.witness);
    },
    prepare: () => p.prepare(),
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
  self.onmessage = ({data: {name, data}}) => {
    try {
      const result = actions[name](data);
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
  return (name, data, transfer = []) => new Promise((resolve, reject) => {
    if (failure) throw failure;
    if (pending) throw Error('Concurrent calls to worker ' + id);
    pending = {resolve, reject};
    worker.postMessage({name, data}, transfer);
  });
}

async function pool(module, zkey, witness, count) {
  const workers = Array.from({length: count}, (_, id) => workerClient(id));
  const first = workers[0];
  await Promise.all(workers.map((call, id) => call('init', {module, zkey, witness, id, count})));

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

  return async () => {
    await Promise.all(workers.map(call => call('prepare')));
    const {proof, publicSignals} = await compute(blinder(), blinder());
    return {
      proof: JSON.parse(decoder.decode(proof)),
      publicSignals: JSON.parse(decoder.decode(publicSignals)),
    };
  };
}

async function bytes(url) {
  const response = await fetch(url);
  if (!response.ok) throw Error(`Failed to load ${url} (HTTP ${response.status})`);
  return new Uint8Array(await response.arrayBuffer());
}

async function setup() {
  const override = new URLSearchParams(location.search).get('workers');
  const count = override === null ? Math.min(navigator.hardwareConcurrency || 1, 8) : Number(override);
  if (!Number.isInteger(count) || count < 1 || count > 8) throw Error('Expected 1 to 8 workers');
  const [circuit, zkey, poseidon, module] = await Promise.all([
    bytes('./circuit2.wasm'), bytes('./circuit2.zkey'),
    bytes('./poseidon.wasm').then(data => WebAssembly.compile(data)),
    bytes('./prover.wasm').then(data => WebAssembly.compile(data)),
  ]);
  const file = {type: 'mem'};
  await snarkjs.wtns.calculate(deposit(poseidon), circuit, file, {sanityCheck: true});
  const witness = file.data;
  const vk = await snarkjs.zKey.exportVerificationKey(zkey);
  return {
    legacy: () => snarkjs.groth16.prove(zkey, witness),
    new: await pool(module, zkey, witness, count),
    verify: (proof, signals) => snarkjs.groth16.verify(vk, signals, proof),
    count,
  };
}

function pageMain() {
  const state = setup();
  const ready = state.then(({count}) => ({workers: count}));
  const busy = new Set();

  async function run(side, n) {
    if (!Number.isSafeInteger(n) || n < 1) throw Error('Expected a positive proof count');
    const ctx = await state;
    if (busy.has(side)) throw Error(`${side} is already running`);
    busy.add(side);
    const ms = [], verified = [];
    let last;
    try {
      for (let index = 1; index <= n; index++) {
        const emit = (phase, elapsedMs) => window.dispatchEvent(new CustomEvent('race:progress', {
          detail: {side, index, total: n, phase, elapsedMs},
        }));
        emit('proving', 0);
        const start = performance.now();
        last = await ctx[side]();
        const elapsed = performance.now() - start;
        ms.push(elapsed);
        emit('verifying', elapsed);
        const ok = await ctx.verify(last.proof, last.publicSignals);
        verified.push(ok);
        emit(ok ? 'verified' : 'failed', elapsed);
        if (!ok) throw Error(`${side} proof ${index} failed verification`);
      }
      return {ms, verified, ...last};
    } finally {
      busy.delete(side);
    }
  }
  window.race = {
    ready,
    runLegacy: n => run('legacy', n),
    runNew: n => run('new', n),
    verify: async (proof, publicSignals) => (await state).verify(proof, publicSignals),
  };
}

if (typeof window === 'undefined') workerMain();
else pageMain();
