export function deposit(module) {
  const decoder = new TextDecoder();
  const bigEndian = bytes => bytes.reduce((n, b) => (n << 8n) + BigInt(b), 0n);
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
