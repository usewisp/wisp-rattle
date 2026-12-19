// Reference interoperability for the in-memory fixture only. No file arguments.
import {createRequire, registerHooks} from 'node:module'
import {dirname, join} from 'node:path'
import {execFileSync} from 'node:child_process'
import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
import {Prover} from '../groth16/wasm/prover.mjs'
import {pool} from '../groth16/tools/workers.mjs'

const original=execFileSync('target/before/cost',['fixture'])
const output=execFileSync('target/after/cost',['fixture'])
assert(output.equals(original),'native fixture mismatch')
let offset=0
function take(){
  const size=output.readUInt32LE(offset)
  offset+=4
  const data=Uint8Array.from(output.subarray(offset,offset+size))
  offset+=size
  return data
}
const [z,w,r,s,proof,signals]=Array.from({length:6},take)
assert.equal(offset,output.length)
function check(actual){
  assert(Buffer.from(proof).equals(actual.proof),'proof JSON differs')
  assert(Buffer.from(signals).equals(actual.publicSignals),'public JSON differs')
}
const require=createRequire(import.meta.url)
const root=dirname(dirname(require.resolve('snarkjs')))
assert.equal(require(join(root,'package.json')).version,'0.7.6')
// Test oracle with the same public constants as cost.rs. Only applies to
// this Node process and its eight-wire synthetic fixture.
let fixed=false
registerHooks({
  load(url,context,next){
    const m=next(url,context)
    if(!url.endsWith('/snarkjs/src/groth16_prove.js'))return m
    const source=Buffer.from(m.source).toString()
      .replace('const r = curve.Fr.random();','const r = Fr.neg(Fr.e(97));')
      .replace('const s = curve.Fr.random();','const s = Fr.e(129);')
    assert(source.includes('Fr.e(97)') && source.includes('Fr.e(129)'))
    fixed=true
    return {...m,source}
  }
})
const {groth16}=await import(join(root,'main.js'))
assert(fixed)
const reference=await groth16.prove(z,w,undefined,{singleThread:true})
check({proof:Buffer.from(JSON.stringify(reference.proof,null,1)),
       publicSignals:Buffer.from(JSON.stringify(reference.publicSignals,null,1))})
const counts=[]
for(const variant of ['default','wide']){
  const module=await WebAssembly.compile(readFileSync('target/'+variant+'.wasm'))
  const p=new Prover(module)
  assert.throws(()=>p.prove(z.subarray(0,32),w,r,s),/invalid prover input/)
  assert.throws(()=>p.prove(z,w,r.subarray(0,31),s),/invalid prover input/)
  check(p.prove(z,w,r,s))
  assert.equal(p.api.reserve(8,32),0)
  p.clear()
  assert.equal(p.api.compute(2,3),0)
  assert.equal(p.api.output_len(),0)
  if(variant==='wide') continue
  for(const n of [2,4,8]){
    const group=pool(module,z,w,n)
    try{
      await group.prepare()
      check(await group.compute(r,s))
      counts.push(n)
    }finally{await group.close()}
  }
}
console.log(JSON.stringify({synthetic:true,native:true,snarkjs:'0.7.6',wasm:['default','wide'],workers:counts,identical:true}))
