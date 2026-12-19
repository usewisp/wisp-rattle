import assert from 'node:assert/strict'
import {fork} from 'node:child_process'
import {once} from 'node:events'
import {readFileSync,writeFileSync} from 'node:fs'
import {sync} from '../sync.mjs'
import {block,oracle,mint2} from '../tools/fixture.mjs'
import {identity,NATIVE_MINT} from '../tools/pool.mjs'
import {hasher,privacycash} from '../tools/reference.mjs'

const module=await WebAssembly.compile(readFileSync('wasm/target/wasm32-unknown-unknown/release/wisp_sync_wasm.wasm'))
const signature=identity(1).sig

function fixture(bytes,expected){
  const offsets=[0]
  for(let i=0;i<expected.count;i++){
    const p=offsets[i]
    offsets.push(p+40+bytes.readUInt32LE(p+4))
  }
  const read=async(a,b)=>bytes.subarray(offsets[a],offsets[b])
  const head=async()=>({pool:'mixed',count:expected.count,root:expected.root})
  const isSpent=async ids=>{
    assert.deepEqual(ids,expected.notes.map(x=>x.nullifier))
    return expected.notes.map(x=>x.slot>=0)
  }
  return {head,read,isSpent,module,signature,batch:100}
}
if(process.argv[2]==='child'){
  const [{data,expected}]=await once(process,'message')
  const opts=fixture(Buffer.from(data,'base64'),expected)
  await sync({...opts,checkpoint:async snapshot=>process.send({snapshot}),
    read:async(a,b)=>{
      if(a===100){
        await opts.read(a,a+50)
        process.send({interrupted:true})
        await new Promise(()=>{})
      }
      return opts.read(a,b)
    }})
}else{
  const n=433
  const {bytes,prefixes}=await block(0,n,true)
  const expected=oracle([prefixes],n)
  const opts=fixture(bytes,expected)
  const {snapshot,...original}=await sync(opts)
  assert.equal(original.root,expected.root)
  assert.deepEqual(original.balances,{[NATIVE_MINT]:'0',[mint2]:'10000205'})
  const [{slot,encrypted,...note}]=expected.notes.filter(x=>x.slot<0)
  assert.deepEqual(original.notes,[note])
  const results=[]
  const pass=test=>{results.push(test);console.log('pass',test)}
  pass('mixed SOL and SPL, legacy layouts, zero amount, all path elements and directions')
  const child=fork(new URL(import.meta.url),['child'])
  let saved
  const exit=once(child,'exit')
  child.on('message',msg=>{
    if(msg.snapshot)saved=msg.snapshot
    if(msg.interrupted)child.kill('SIGKILL')
  })
  child.send({expected,data:bytes.toString('base64')})
  assert.equal((await exit)[1],'SIGKILL')
  assert.equal(saved.count,100)
  async function same(args){
    const {snapshot:next,...actual}=await sync({...opts,...args})
    assert.deepEqual(actual,original)
    assert.equal(next.count,n)
  }
  const calls=[]
  await same({snapshot:JSON.parse(JSON.stringify(saved)),read:async(a,b)=>{
    calls.push([a,b]);return opts.read(a,b)
  }})
  assert.deepEqual(calls,[[100,200],[200,300],[300,400],[400,433]])
  pass('SIGKILL halfway through second range, resume from 100')
  await same({snapshot,read:async()=>assert.fail('unnecessary read')})
  pass('unchanged snapshot with fresh spent evidence, zero reads')
  const spent=await sync({...opts,snapshot,read:async()=>assert.fail('prefix fetched'),
    isSpent:async ids=>ids.map(()=>true)})
  assert.deepEqual(spent.notes,[])
  assert.deepEqual(spent.balances,{[NATIVE_MINT]:'0',[mint2]:'0'})
  pass('new spend with unchanged output count')
  const invalid=async(over,re,label)=>{
    await assert.rejects(sync({...opts,...over}),re)
    pass(label)
  }
  await invalid({read:async(a,b)=>(await opts.read(a,b)).subarray(0,-1)},/short range/,'short range rejected')
  await invalid({read:async(a,b)=>Buffer.concat([await opts.read(1,2),await opts.read(0,1),await opts.read(2,b)])},/reordered/,'reordered range rejected')
  await invalid({snapshot,head:async()=>({...await opts.head(),pool:'other'})},/pool mismatch/,'different pool rejected')
  await invalid({snapshot,signature:identity(2).sig},/authentication/,'wrong signature rejected')
  const broken=structuredClone(snapshot)
  broken.data[0]^=1
  await invalid({snapshot:broken},/authentication/,'snapshot corruption rejected')
  await invalid({snapshot,isSpent:async()=>new Array(3)},/spent flag/,'sparse spent flags rejected')
  await invalid({snapshot,head:async()=>({...await opts.head(),root:'0'})},/root mismatch/,'wrong trusted root rejected')
  await invalid({read:async(a,b)=>{
    const part=Buffer.from(await opts.read(a,b))
    const p=(await opts.read(0,7)).length
    part[p+8]^=1
    return part
  }},/commitment/,'wrong owned commitment rejected')
  let first=true
  const {MerkleTree}=privacycash()
  const leaves=[]
  for(let i=0;i<153;i++){
    const le=Buffer.from((await opts.read(i,i+1)).subarray(8,40))
    leaves.push(String(BigInt('0x'+le.reverse().toString('hex'))))
  }
  const oldRoot=new MerkleTree(26,hasher,leaves).root()
  const ranges=[]
  await same({
    head:async()=>first?{pool:'mixed',count:153,root:oldRoot}:opts.head(),
    read:async(a,b)=>{first=false;ranges.push([a,b]);return opts.read(a,b)},
    isSpent:async ids=>expected.notes.slice(0,ids.length).map(x=>x.slot>=0)
  })
  assert.deepEqual(ranges,[[0,100],[100,153],[153,253],[253,353],[353,433]])
  pass('growth mid-read from 153 to 433, exact suffix')
  const repeated=Buffer.from(await opts.read(7,8))
  repeated.writeUInt32LE(n)
  await invalid({snapshot,head:async()=>({...await opts.head(),count:n+1}),
    read:async()=>repeated},/duplicate commitment/,'replay across snapshot boundary rejected')
  const empty=await sync({...opts,head:async()=>({pool:'empty',count:0,root:new MerkleTree(26,hasher).root()}),
    read:async()=>assert.fail('read on empty pool'),isSpent:async()=>assert.fail('RPC on empty pool')})
  assert.deepEqual(empty.notes,[])
  assert.deepEqual(empty.balances,{})
  pass('empty pool with no range or spent request')
  writeFileSync('measurements/faults.json',JSON.stringify({passed:results,resume:calls,growth:ranges},null,2)+'\n')
}
