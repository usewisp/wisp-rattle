// Circom 2 ABI for circuit2. Reuse compiled code, never reuse a witness.
function signalId(name) {
  let h = 0xcbf29ce484222325n;
  for (let i = 0; i < name.length; i++) {
    h = BigInt.asUintN(64, (h ^ BigInt(name.charCodeAt(i))) * 0x100000001b3n);
  }
  return [Number(h >> 32n), Number(h & 0xffffffffn)];
}

export function calculator(module) {
  const runtime = {
    exceptionHandler(code) { throw Error('Circuit input rejected (' + code + ')'); },
    printErrorMessage() {}, writeBufferMessage() {}, showSharedRWMemory() {},
  };
  const api = new WebAssembly.Instance(module, {runtime}).exports;
  if (api.getVersion() !== 2 || api.getFieldNumLen32() !== 8 ||
      new Uint8Array(new Uint32Array([1]).buffer)[0] !== 1) throw Error('Unsupported circuit ABI');
  const size = api.getWitnessSize();
  const offset = api.getSharedRWMemoryStart();
  const shared = () => new Uint32Array(api.memory.buffer, offset, 8);
  api.getRawPrime();
  const modulus = shared().slice();
  const prime = modulus.reduceRight((a,b) => (a << 32n) + BigInt(b), 0n);
  return (input, trace = {}) => {
    api.init(1);
    let total = 0;
    for (const [name, value] of Object.entries(input)) {
      const [hi,lo] = signalId(name);
      const values = Array.isArray(value) ? value.flat(Infinity) : [value];
      if (api.getInputSignalSize(hi,lo) !== values.length) throw Error('Invalid signal '+name);
      for (let i = 0; i < values.length; i++) {
        const item = values[i];
        if (typeof item !== 'bigint' && !Number.isSafeInteger(item) &&
            !(typeof item === 'string' && /^(-?\d+|0x[0-9a-f]+)$/i.test(item))) throw Error('Invalid integer');
        let n = BigInt(item) % prime;
        if (n < 0n) n += prime;
        const words = shared();
        for (let j = 0; j < 8; j++, n >>= 32n) words[j] = Number(n & 0xffffffffn);
        api.setInputSignal(hi,lo,i);
        total++;
      }
    }
    if (total !== api.getInputSize()) throw Error('Incomplete circuit inputs');
    const start = performance.now();
    const words = new Uint32Array(19 + 8 * size);
    words.set([0x736e7477,2,2,1,40,0,32,...modulus,size,2,size*32,0]);
    let block = shared();
    for (let i = 0; i < size; i++) {
      api.getWitness(i);
      if (!block.length) block = shared();
      words.set(block, 19 + 8*i);
    }
    trace.readout = performance.now() - start;
    return new Uint8Array(words.buffer);
  };
}
