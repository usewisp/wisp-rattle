import assert from 'node:assert/strict'
import { wasm, io, output, load, get, put, decimal } from './wasm.mjs'
import { n, k, count, measure } from './benchmark.mjs'

function hosted(steps, warmup) {
  let a = '1'
  for (let i=0; i<steps; i++) a = decimal([a, warmup ? '7' : String(i)])
  return a
}
hosted(2000,true)
const [chain_digest, ns_per_hash] = measure(() => hosted(n,false),n)
function internal(decimal) {
  wasm.chain(2000,decimal,true)
  const [length, ns] = measure(() => wasm.chain(n,decimal,false),n)
  assert.equal(output(length),chain_digest)
  return ns
}
const internal_decimal_ns_per_hash = internal(true)
const raw_ns_per_hash = internal(false)
load(Array.from({length:count},(_,i) => i+1))
const [,build_ns] = measure(() => wasm.build())
const root = get(0)
assert(wasm.path(count-1))
put(27,count)
put(28,root)
const [verified,verify_ns] = measure(() => Boolean(wasm.verify()))
assert(verified)
function prepareNote() {
  io().fill(0,0,128)
  io()[31] = 1
  put(1,1)
  put(2,42)
  io()[127] = 1
}
prepareNote()
wasm.note(1)
prepareNote()
const [,note_ns] = measure(() => wasm.note(1))
const commitment = get(3), nullifier = get(5)
console.log(JSON.stringify({impl:'wisp_poseidon Wasm ' + process.version,n,chain_digest,ns_per_hash,
  internal_decimal_ns_per_hash,raw_ns_per_hash,depth:26,k,leaves:count,root,build_ns,verify_ns,verified,commitment,nullifier,note_ns}))
