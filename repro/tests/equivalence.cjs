// Offline, disposable fixtures only. Matches the squares circuit, setup and
// fixed blinders of rattle/tools/synthetic.cjs. All setup data stays in RAM.
const os = require('node:os')
const cpus = os.cpus().slice(0, 4)
os.cpus = () => cpus
const assert = require('node:assert/strict')
const fs = require('node:fs')
const crypto = require('node:crypto')
const { powersOfTau, zKey, groth16 } = require('snarkjs')
const { buildBn128 } = require('ffjavascript')
const { writeR1cs } = require('r1csfile')
const { Prover } = require('../wasm/prover.mjs')
const mem = () => ({ type: 'mem' })
const le = n => Buffer.from(n.toString(16).padStart(64, '0'), 'hex').reverse()
const u32 = n => { const b = Buffer.alloc(4); b.writeUInt32LE(n); return b }
const sha = data => crypto.createHash('sha256').update(data).digest('hex')

async function fixture(curve, count, power) {
  const { Fr: F, r: prime } = curve
  const init = mem(), beacon = mem(), ptau = mem(), circuit = mem(), z = mem()
  await powersOfTau.newAccumulator(curve, power, init)
  await powersOfTau.beacon(init, beacon, 'test', '93'.repeat(32), 10)
  await powersOfTau.preparePhase2(beacon, ptau)
  const nVars = count + 2
  const map = Array.from({length: nVars}, (_, i) => i)
  const term = i => ({ [i]: F.one })
  const constraints = map.slice(2).map(i => [term(i), term(i), term(i === nVars - 1 ? 1 : i + 1)])
  await writeR1cs(circuit, { F, prime, n8: 32, nVars, nOutputs: 1,
    nPubInputs: 0, nPrvInputs: 1, nLabels: nVars, constraints, map })
  await zKey.newZKey(circuit, ptau, z)
  const vk = await zKey.exportVerificationKey(z)
  function check(provers, x, r, s) {
    const w = [1n, 0n, x]
    for (let i = 2; i < nVars; i++) w[i === nVars - 1 ? 1 : i + 1] = w[i] ** 2n % prime
    const bytes = Buffer.concat([Buffer.from('wtns'), ...[2, 2, 1, 40, 0, 32].map(u32),
      le(prime), ...[nVars, 2, nVars * 32, 0].map(u32), ...w.map(le)])
    const results = provers.map(p => p.prove(z.data, bytes, le(r), le(s)))
    const ref = results[0]
    if (count === 1000) {
      // Run the worker path on each instance with stride one.
      for (const p of provers) {
        for (let i = 0; i < 3; i++) p.put(i + 4, p.read(p.api.coset(i)))
        p.put(4, p.read(p.api.make_h()))
        p.put(5, p.read(p.api.windows(0, 1)))
        assert.deepEqual(p.result(p.api.finish()), ref)
      }
    }
    for (const result of results.slice(1)) assert.deepEqual(result, ref)
    const signals = JSON.parse(Buffer.from(ref.publicSignals))
    assert.deepEqual(signals, [String(w[1])])
    return { ref, signals }
  }
  return async (...args) => {
    const { ref, signals } = check(...args)
    assert(await groth16.verify(vk, signals, JSON.parse(Buffer.from(ref.proof))))
    return ref
  }
}

async function main() {
  const orig = fs.readFileSync(process.argv[2] || 'prover.wasm')
  const rebuilt = fs.readFileSync('prover.wasm')
  const relative = fs.readFileSync('prover.relative.wasm')
  assert.equal(sha(orig), '1e5c596f95d3ab1b6078990b52ceef96d95f4d764c1bf4296abbf1c1a6f2dd46')
  assert.deepEqual(orig, rebuilt)
  assert.equal(relative.length, orig.length)
  const diffs = []
  for (let i = 0; i < orig.length; i++) if (orig[i] !== relative[i]) diffs.push(i)
  assert.deepEqual(diffs, [127339, 127412, 127507, 127661, 127803, 127884])
  const modules = [orig, rebuilt, relative].map(bytes => new WebAssembly.Module(bytes))
  for (const mod of modules) {
    assert.deepEqual(WebAssembly.Module.imports(mod), [])
    assert.deepEqual(WebAssembly.Module.exports(mod), WebAssembly.Module.exports(modules[0]))
  }
  const provers = modules.map(m => new Prover(m))
  const curve = await buildBn128()
  try {
    const fixed = await fixture(curve, 1000, 10)
    // The reference CLI negates argv[5] when constructing the second blinder.
    const a = await fixed(provers, 7n, 123456789n, curve.r - 987654321n)
    const b = await fixed(provers, 7n, 424242n, curve.r - 777777n)
    // Native fixture bytes from squares-groth16-1-release.json.
    assert.equal(sha(a.proof), '307dc524f26d162e8e37c47573e10c483533a95def51d42c23e229629fa3678e')
    assert.equal(sha(b.proof), '4ef29f623d77ab71b2063ec8590440742b3180cbe15b2d56178b61e497b84050')
    assert.equal(sha(a.publicSignals), 'ad6932865c36c6cb6e21521e96fe186d68f3f943ce691acf570d0de77192092c')
    assert.notDeepEqual(a.proof, b.proof)
    assert.deepEqual(a.publicSignals, b.publicSignals)
    console.log(JSON.stringify({squares: 1000, verified: 2, proof_sha256: [sha(a.proof), sha(b.proof)],
      public_sha256: sha(a.publicSignals)}))
    const small = await fixture(curve, 8, 4)
    const sample = () => BigInt('0x' + crypto.randomBytes(31).toString('hex'))
    const seen = new Set()
    while (seen.size < 200) {
      const x = sample()
      if (seen.has(x)) continue
      await small(provers, x, sample(), sample())
      seen.add(x)
    }
    console.log(JSON.stringify({squares: 8, random_witnesses: seen.size, modules: provers.length,
      identical_proof_and_signals: true, verified: seen.size}))
  } finally {
    await curve.terminate()
  }
}
main().catch(err => { console.error(err); process.exitCode = 1 })
