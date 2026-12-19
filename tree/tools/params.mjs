import { optimize } from './sparse.mjs'
import { readFileSync, writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { require, hasher, p } from './reference.mjs'

// In 0.2.1 each parameter is stored high half first by two consecutive
// v128.const / v128.store pairs. Each half itself is little endian.
const wasm = readFileSync(require.resolve('@lightprotocol/hasher.rs/simd.wasm'))
const pair = /\xfd\x0c(.{16})\xfd\x0b\x04\xb0\xed\x01\x20.\xfd\x0c(.{16})\xfd\x0b\x04\xa0\xed\x01/gs
const values = []
for (const [, hi, lo] of wasm.toString('latin1').matchAll(pair)) {
  const hex = Buffer.from(lo + hi, 'latin1').reverse().toString('hex')
  values.push(BigInt('0x' + hex))
}
assert.equal(values.length, 7116)
function literal(x) {
  assert(x < p)
  const mont = (x << 256n) % p
  const words = mont.toString(16).padStart(64, '0').match(/.{16}/g).reverse()
  return 'Fr([\n        0x' + words.join(',\n        0x') + ',\n    ])'
}
let out = '// Plain and sparse Poseidon parameters in Montgomery form. See tools/params.mjs.\nuse crate::field::Fr;\n'
let pos = 0, total = 0
for (const [i, partial] of [56, 57, 56, 60].entries()) {
  const t = i + 2
  const rounds = partial + 8
  const c = values.slice(pos, pos += rounds * t)
  const m = values.slice(pos, pos += t * t)
  // Check the extraction, ordering and mix orientation before writing.
  let state = Array.from({length:t}, (_, j) => BigInt(j))
  const expected = hasher.poseidonHashString(state.slice(1).map(String))
  for (let r = 0; r < rounds; r++) {
    const s = state.map((v, j) => {
      const x = v + c[r*t+j]
      return j === 0 || r < 4 || r >= rounds-4 ? x**5n % p : x % p
    })
    state = s.map((_, row) => s.reduce((a,v,j) => a + m[row*t+j]*v, 0n) % p)
  }
  assert.equal(String(state[0]), expected)
  for (const [name, entries] of [['C', c], ['M', m], ...optimize(c, m, t, partial, p)]) {
    total += entries.length
    out += '\npub(crate) static ' + name + t + ': [Fr; ' + entries.length + '] = [\n'
    for (const x of entries) out += '    ' + literal(x) + ',\n'
    out += '];\n'
  }
}
writeFileSync(new URL('../src/params.rs', import.meta.url), out)
console.log('Checked', pos, 'plain parameters and wrote', total, 'including optimized tables')
