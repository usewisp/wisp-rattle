// Alternate builds within the same Node process. Check raw chain digests,
// per-pair outputs, and the level-by-level tree against the full builder.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { measure } from './benchmark.mjs'

const variants = {}
const n = 4096
for (const name of ['scalar','wide','simd']) {
  const bin = readFileSync(new URL('../wasm/target/'+name+'.wasm',import.meta.url))
  const { instance } = await WebAssembly.instantiate(bin)
  const w = instance.exports
  const ptr = w.buffer()
  const slots = w.batch_buffer(n)
  assert(slots)
  function chain() {
    const len = w.chain(n,0,0)
    return Buffer.from(w.memory.buffer,ptr,len).toString('ascii')
  }
  w.chain(2000,0,1)
  variants[name] = {w,ptr,slots,chain,bytes:bin.length}
}

const digest = variants.scalar.chain()
const result = {n,digest}
for (const [name,{bytes}] of Object.entries(variants)) result[name] = {bytes,raw_ns:[]}
// Interleave 10 shorter blocks per sample to distribute host load.
result.blocks = 10
const names = Object.keys(variants)
for (let i=0;i<5;i++) {
  const totals = {scalar:0,simd:0,wide:0}
  for (let b=0;b<result.blocks;b++) {
    for (let j=0;j<names.length;j++) {
      const name = names[(i+b+j)%names.length]
      const [value,time] = measure(variants[name].chain)
      assert.equal(value,digest)
      totals[name] += time
    }
  }
  for (const name of names) result[name].raw_ns.push(Math.round(totals[name]/(n*result.blocks)))
}

const {w,ptr,slots} = variants.scalar
const io = Buffer.from(w.memory.buffer,ptr,64)
const batch = Buffer.from(w.memory.buffer,slots,32*n)
const leaves = Buffer.alloc(32*n)
for (let i=0;i<n;i++) leaves.writeUInt32LE(i+1,i*32)
function byteChain() {
  io.fill(0)
  io[0] = 1
  for (let i=0;i<n;i++) {
    io.writeUInt32LE(i,32)
    if (!w.hash_raw(2)) throw Error('rejected pair')
  }
}
const pairs = Buffer.alloc(16*n)
function singles() {
  for (let i=0;i<n/2;i++) {
    leaves.copy(io,0,i*64,i*64+64)
    if (!w.hash_raw(2)) throw Error('rejected pair')
    io.copy(pairs,i*32,0,32)
  }
}
function levels() {
  let len = n
  for (let level=0;level<26;level++) {
    if (!w.merkle_level(len,level)) throw Error('rejected level')
    len = Math.ceil(len/2)
  }
}
const decimal = bytes => BigInt('0x'+Buffer.from(bytes).reverse().toString('hex')).toString()
const root = JSON.parse(readFileSync(new URL('../measurements/native.json',import.meta.url))).root
leaves.copy(batch)
levels() // populate the cache of empty subtrees
result.scalar.byte_chain_ns = []
result.scalar.single_pairs_ns = []
result.scalar.batch_pairs_ns = []
result.scalar.levels_ns = []
for (let i=0;i<5;i++) {
  result.scalar.byte_chain_ns.push(measure(byteChain,n)[1])
  assert.equal(decimal(io.subarray(0,32)),digest)
  result.scalar.single_pairs_ns.push(measure(singles,n/2)[1])
  leaves.copy(batch)
  const [ok,time] = measure(()=>w.hash_pairs(n/2),n/2)
  assert(ok)
  result.scalar.batch_pairs_ns.push(time)
  assert.deepEqual(batch.subarray(0,pairs.length),pairs)
  leaves.copy(batch)
  result.scalar.levels_ns.push(measure(levels)[1])
  assert.equal(decimal(batch.subarray(0,32)),root)
}
console.log(JSON.stringify(result))
