import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {engine,pool,workerMain} from './pool.mjs'
import {Worker} from 'node:worker_threads'

const module=await WebAssembly.compile(readFileSync(process.env.WASM_FILE||'wasm/target/wasm32-unknown-unknown/release/wisp_tree_wasm.wasm'))
const {call,enter,view,api}=engine(module)
const number=bytes=>BigInt('0x'+Buffer.from(bytes).reverse().toString('hex')).toString()
const groups=[]
for(const line of readFileSync('tests/reference.txt','utf8').trim().split('\n')){
  const [a,b,...path]=line.split(' ')
  if(path.length===0)groups.push({n:+a,root:b,cases:[]})
  else groups.at(-1).cases.push({i:+a,b,path})
}
let checked=0
for(const {n,root,cases} of groups){
  const input=new Uint8Array(32*n)
  const d=new DataView(input.buffer)
  for(let i=0;i<n;i++){
    d.setUint32(32*i,i+1,true)
    d.setUint32(32*i+28,i+1,true)
  }
  const watch=cases.map(r=>r.i).sort((a,b)=>a-b)
  for(const compact of [true,false]){
    assert.equal(number(enter(0,compact,input,watch)),root)
    for(const {i,b,path} of cases){
      const out=view(call(6,0,i))
      assert.equal(out.length,858)
      assert.equal(out.subarray(832).join(''),b)
      assert.deepEqual(path,Array.from({length:26},(_,j)=>number(out.subarray(32*j,32*j+32))))
      assert.equal(call(8,0,i),1)
      out[832]^=1
      assert.equal(api.run(8,0,i),0)
      checked++
    }
    const saved=view(call(4)).slice()
    call(9)
    view(saved.length).set(saved)
    assert.equal(number(view(call(5))),root)
    saved[16]^=1
    view(saved.length).set(saved)
    assert.equal(api.run(5),0)
    call(9)
  }
  if(n===4097){
    const workers=await pool(module,4,Worker,engine,workerMain)
    try{
      const main=engine(module)
      for(const variant of ['build','chunked']){
        const bytes=Buffer.from(input)
        const r=await workers[variant](main,bytes,watch,true)
        assert.equal(bytes.length,input.length)
        assert.equal(number(r.root),root)
        for(const {i} of cases){main.call(6,0,i);main.call(8,0,i)}
      }
    }finally{workers.close()}
  }
}
view(32).fill(255)
assert.equal(api.run(0,1,1,0),0)
console.log('Verified '+checked+' WASM paths, snapshots, worker assembly and rejection cases')
