// Synthetic allocation workload only. No real setup, transaction or witness.
// Dense nonzero placeholders exercise the largest MSM tables. These are
// parser-compatible buffers, not a proving setup or a correctness test.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { Prover } from '../wasm/prover.mjs'

const n = 33862, domain = 65536, signals = 7, terms = 32474
const mod = new WebAssembly.Module(readFileSync(process.argv[2] || 'prover.wasm'))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const u32 = n => { const b = Buffer.alloc(4); b.writeUInt32LE(n); return b }
const le = hex => Buffer.from(hex.padStart(64, '0'), 'hex').reverse()
function container(magic, sections) {
  const parts = [Buffer.from(magic), u32(2), u32(sections.length)]
  sections.forEach((b, i) => parts.push(u32(i + 1), u32(b.length), u32(0), b))
  return Buffer.concat(parts)
}
const q = le('30644e72e131a029b85045b68181585d97816a916871ca8d3c208c16d87cfd47')
const r = le('30644e72e131a029b85045b68181585d2833e84879b9709143e1f593f0000001')
const coeff = Buffer.alloc(4 + terms * 44)
coeff.writeUInt32LE(terms)
for (let i = 0; i < terms; i++) {
  const pos = 4 + 44 * i
  coeff.writeUInt32LE(i % 2, pos)
  coeff.writeUInt32LE(i >> 1, pos + 4)
  coeff.writeUInt32LE(i + 1, pos + 8)
  coeff.writeUInt32LE(1, pos + 12)
}
const dense = bytes => Buffer.alloc(bytes, 1)
const z = container('zkey', [
  u32(1), Buffer.concat([u32(32), q, u32(32), r, u32(n), u32(signals), u32(domain), dense(576)]),
  dense((signals + 1) * 64), coeff, dense(n * 64), dense(n * 64), dense(n * 128),
  dense((n - signals - 1) * 64), dense(domain * 64), Buffer.alloc(1696)
])
const values = Buffer.alloc(n * 32)
values[0] = 1
for (let i = 1; i < n; i++) {
  const value = createHash('sha256').update(u32(i)).digest()
  value[31] &= 31
  value.copy(values, i * 32)
}
const w = container('wtns', [Buffer.concat([u32(32), r, u32(n)]), values])
assert.equal(z.length, 16461496)
assert.equal(w.length, 1083660)
const blind = le('1234')
const pages = p => p.api.memory.buffer.byteLength / 65536
const direct = new Prover(mod)
const trace = {initial: pages(direct)}
direct.put(0, z)
trace.slot0 = pages(direct)
direct.put(1, w)
trace.slot1 = pages(direct)
direct.prepare()
trace.parsed = pages(direct)
const ref = direct.compute(blind, blind)
trace.compute = pages(direct)
for (let i = 1; i <= 3; i++) {
  assert.deepEqual(direct.prove(z, w, blind, blind), ref)
  trace['reprove' + i] = pages(direct)
}
console.log(JSON.stringify({mode:'direct', pages:trace}))

// Reproduce the race scheduler's slot lifetimes and ordering serially.
const pool = [new Prover(mod), new Prover(mod)]
for (const p of pool) { p.put(0, z); p.put(1, w) }
const first = pool[0]
for (let run = 1; run <= 3; run++) {
  const pagesByPhase = {}
  const mark = name => { pagesByPhase[name] = pool.map(pages) }
  for (const p of pool) p.prepare()
  mark('parsed')
  const abc = [0, 1, 2].map(i => {
    const p = pool[i % 2]
    return p.read(p.api.coset(i))
  })
  mark('cosets')
  abc.forEach((v, i) => first.put(4 + i, v))
  const h = first.read(first.api.make_h())
  mark('make_h')
  const parts = pool.map((p, i) => {
    p.put(4, h)
    return p.read(p.api.windows(i, 2))
  })
  mark('windows')
  const stride = 193
  const ordered = Buffer.alloc(parts[0].length + parts[1].length)
  parts.forEach((part, i) => {
    for (let j = 0; j < part.length; j += stride)
      ordered.set(part.subarray(j, j + stride), j * 2 + i * stride)
  })
  first.put(2, blind)
  first.put(3, blind)
  first.put(5, ordered)
  assert.deepEqual(first.result(first.api.finish()), ref)
  mark('finish')
  console.log(JSON.stringify({mode:'two instances', run, records:ordered.length / stride, pages:pagesByPhase}))
}
