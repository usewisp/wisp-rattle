import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {engine} from './runtime.mjs'
import {workerPool} from './workers.mjs'
import {identity,frame,NATIVE_MINT} from './pool.mjs'
const wasm=await WebAssembly.compile(readFileSync('wasm/target/wasm32-unknown-unknown/release/wisp_scan_wasm.wasm'))
const {sig,service}=identity()
const core=engine(wasm,sig)
const row=service.encrypt('1|2|3|'+NATIVE_MINT)
const good=frame(0,row)
const bad=frame(8,service.encrypt('not a note'))
assert.equal(core.scan(good),1)
const expected=core.finish()
assert.throws(()=>core.scan(bad),/failed -10/)
assert.equal(core.finish().length,0)
assert.throws(()=>core.scan(good.subarray(1)))
const pool=await workerPool(wasm,sig,engine.toString())
try {
  for (const n of [0,1,2,3,4,33]) {
    const bytes=Buffer.concat(Array.from({length:n},(_,i)=>frame(i,row)))
    assert.equal(await pool.scan(bytes),n)
    assert.equal(core.scan(bytes),n)
    assert.deepEqual(await pool.finish(),core.finish())
    assert.equal(bytes.length,n*good.length)
    if(n===1)assert.deepEqual(expected,core.finish())
  }
  await assert.rejects(pool.scan(Buffer.concat([good,good])),/order/)
} finally {await pool.close()}
console.log('WASM error handling and worker boundaries passed')
const miss=Buffer.from(row)
miss[20]^=1
const padded=core.scanPadded(Buffer.concat([good,frame(4,miss),bad]))
assert.equal(padded.length,3*151)
assert.deepEqual([...padded.subarray(0,2)],[1,0])
assert.deepEqual(padded.subarray(2,151),expected)
assert(padded.subarray(151,303).every(x=>x===0))
assert.equal(padded[303],1)
assert(padded.subarray(304).every(x=>x===0))
core.clear()
assert.throws(()=>core.scan(good))
console.log('Padded slots and session reset passed')
