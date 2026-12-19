import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { wasm, decimal, io, get, put, load } from './wasm.mjs'

function lines(name) {
  return readFileSync(new URL('../tests/'+name+'.txt',import.meta.url),'utf8').trimEnd().split('\n')
}
function expectSlots(expected) {
  for (const [slot,value] of expected.entries()) assert.equal(get(slot),value)
}

const counts = [0,0,0,0]
for (const name of ['edges','poseidon']) {
  for (const line of lines(name)) {
    const v = line.split(' '), expected = v.pop()
    assert.equal(decimal(v),expected,line)
    if (name === 'poseidon') counts[v.length-1]++
    if (v.every(s => /^\d+$/.test(s) && BigInt(s) < (1n<<256n))) {
      v.forEach((x,i) => put(i,x))
      assert.equal(wasm.hash_raw(v.length) ? get(0) : 'reject',expected,line)
    }
  }
}
assert.deepEqual(counts,[10000,10000,10000,10000])
for (const line of lines('field')) {
  const [x,y,sum,diff,prod,pow,hex] = line.split(' ')
  Buffer.from(hex,'hex').reverse().copy(io())
  put(1,y)
  wasm.arithmetic()
  expectSlots([sum,diff,prod,pow,x,'1'])
}
const leaves = []
for (const line of lines('notes')) {
  const [hex,priv,pub,amount,blind,index,,mintBytes,mint,c,sig,nf] = line.split(' ')
  Buffer.from(hex,'hex').copy(io())
  put(1,amount)
  put(2,blind)
  Buffer.from(mintBytes,'hex').copy(io(),96)
  wasm.note(Number(index))
  expectSlots([priv,pub,mint,c,sig,nf])
  leaves.push(c)
}
wasm.zeros()
expectSlots(lines('zeros'))
load([])
wasm.build()
assert.equal(get(0),lines('zeros')[26])
assert(!wasm.path(0))
let size = 0, root
for (const line of lines('trees')) {
  const [count,idx,expected,bits,...siblings] = line.split(' ')
  if (Number(count) !== size) {
    size = Number(count)
    load(leaves.slice(0,size))
    wasm.build()
    root = get(0)
    assert(!wasm.path(size))
  }
  assert.equal(root,expected)
  assert(wasm.path(Number(idx)))
  expectSlots(siblings)
  assert.equal(io().subarray(832,858).join(''),bits)
  put(27,leaves[idx])
  put(28,root)
  assert(wasm.verify())
  io()[832] ^= 1
  assert(!wasm.verify())
}
// Canonical pairs, including the final partial batch of the fixture.
const pairs = lines('poseidon').map(s => s.split(' ')).filter(v => v.length === 3)
function batch(values) {
  const ptr = wasm.batch_buffer(values.length)
  assert(ptr)
  const slots = Buffer.from(wasm.memory.buffer, ptr, values.length*32)
  for (const [i,x] of values.entries()) {
    put(0,x)
    io().copy(slots,32*i,0,32)
  }
  return i => {
    Buffer.from(wasm.memory.buffer,ptr+32*i,32).copy(io())
    return get(0)
  }
}
for (let i=0;i<pairs.length;i+=2048) {
  const chunk = pairs.slice(i,i+2048)
  const read = batch(chunk.flatMap(([a,b]) => [a,b]))
  assert(wasm.hash_pairs(chunk.length))
  chunk.forEach((v,j) => assert.equal(read(j),v[2]))
}
for (const count of [1,2,3,7,16,31,32,33,4096]) {
  const input = count === 4096 ? Array.from({length:count},(_,i)=>i+1) : leaves.slice(0,count)
  load(input)
  wasm.build()
  const expected = get(0)
  const read = batch(input)
  let n = count
  for (let level=0;level<26;level++) {
    assert(wasm.merkle_level(n,level))
    n = Math.ceil(n/2)
  }
  assert.equal(read(0),expected)
}
assert(!wasm.hash_raw(0))
assert(!wasm.hash_raw(5))
assert(!wasm.batch_buffer(0xffffffff))
batch([1,2,3,2n**256n-1n])
assert(!wasm.hash_pairs(2))
assert(!wasm.hash_pairs(3))
assert(!wasm.hash_pairs(0xffffffff))
assert(!wasm.merkle_level(4,0))
assert(!wasm.merkle_level(5,0))
assert(!wasm.merkle_level(1,26))
assert(!wasm.merkle_level(3,25))
assert(wasm.hash_pairs(0))
assert(wasm.merkle_level(0,0))
console.log(JSON.stringify({passed:true,pairs:pairs.length,levelTrees:9,counts,edges:lines('edges').length,field:lines('field').length,
  notes:leaves.length,zeros:lines('zeros').length,paths:lines('trees').length}))
io().fill(255)
assert(!wasm.note(0))
assert(!wasm.arithmetic())
assert(!wasm.push_leaf())
assert(!wasm.verify())
assert(!wasm.reset(0xffffffff))
wasm.clear()
assert(io().every(b=>b===0))
