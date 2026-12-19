// Only synthetic public test identities. SDK encryption still chooses fresh IVs.
import {identity,legacy,installNoteCodec,NATIVE_MINT} from './pool.mjs'
import {hasher,privacycash} from './reference.mjs'
import {Worker,workerData,parentPort} from 'node:worker_threads'
import {writeFileSync,appendFileSync} from 'node:fs'
const {MerkleTree}=privacycash()
const sizes=[10000,100000,1000000]
const ends=sizes.flatMap(n=>[n,n+1000])
const width=4096
export const mint2='EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v'
export function little(x){return Buffer.from(BigInt(x).toString(16).padStart(64,'0'),'hex').reverse()}
export async function block(start,end,mixed=false){
 const mine=identity(1).service, other=identity(2).service
 const decrypt=installNoteCodec(identity(1).service)
 const owned=[],rows=[],leaves=[]
 for(let i=start;i<end;i++){
  const offset=sizes.map(n=>i-n).find(d=>[-1000,-321,-10,137,982].includes(d))
  const own=offset!==undefined||[7,80,101,205].includes(i)
  const service=own?mine:other
  const amount=i===101?0:10000000+i
  const mint=mixed&&i===205?mint2:NATIVE_MINT
  const note={amount,blinding:String(1234567+i),mintAddress:mint,index:i+2}
  const bytes=i===7||i===80?legacy(service,i===7?1:2,amount,i+2,mint)
    :i%10===0?service.encryptUtxoDecryptedDoNotUse(note):service.encryptUtxo(note)
  const u=await (own?decrypt:other).decryptUtxo(bytes,hasher)
  const c=u.getCommitment()
  leaves.push(c)
  const header=Buffer.alloc(40)
  header.writeUInt32LE(i)
  header.writeUInt32LE(bytes.length,4)
  little(c).copy(header,8)
  rows.push(header,bytes)
  if(own&&amount){
   u.index=i
   owned.push({index:i,amount:String(amount),mint,commitment:c,nullifier:await u.getNullifier(),
    blinding:u.blinding.toString(),version:u.version==='v1'?1:2,encrypted:bytes.toString('hex')})
  }
 }
 const prefixes={}
 for(const n of [...new Set([...ends.filter(n=>start<n&&n<end),end])]){
  const tree=new MerkleTree(12,hasher,leaves.slice(0,n-start))
  prefixes[n]={root:tree.root(),notes:owned.filter(o=>o.index<n).map(o=>({...o,...tree.path(o.index-start)}))}
 }
 return {bytes:Buffer.concat(rows),prefixes}
}
export function oracle(parts,n){
 const rows=parts.slice(0,Math.ceil(n/width)).map((x,i)=>x[Math.min(n,(i+1)*width)])
 const zero=new MerkleTree(12,hasher).root()
 const tree=new MerkleTree(14,hasher,rows.map(r=>r.root),{zeroElement:zero})
 const notes=rows.flatMap((r,i)=>r.notes.map(o=>{
  const upper=tree.path(i)
  const slot=o.index===7?0:o.index===80?1:o.index===205?-1:
   sizes.some(k=>o.index===k-321||o.index===k+982||n>k+1000&&o.index<k+1000)?o.index%2:-1
  return {...o,slot,pathElements:o.pathElements.concat(upper.pathElements),pathIndices:o.pathIndices.concat(upper.pathIndices)}
 }))
 return {count:n,root:tree.root(),notes}
}
async function build(max){
 const parts=[],ready=new Map()
 let pos=0,next=0
 writeFileSync('target/feed.bin','')
 const threads=Array.from({length:8},()=>new Worker(new URL(import.meta.url),{workerData:true}))
 await Promise.all(threads.map(w=>new Promise((resolve,reject)=>{
  function dispatch(){
   if(pos>=max){w.terminate().then(resolve);return}
   w.postMessage([pos,Math.min(max,pos+width)])
   pos+=width
  }
  w.on('error',reject)
  w.on('message',({start,data})=>{
   ready.set(start,data)
   while(ready.has(next)){
    const {prefixes,bytes}=ready.get(next)
    ready.delete(next)
    appendFileSync('target/feed.bin',bytes)
    parts.push(prefixes)
    for(const n of ends.filter(x=>x>next&&x<=next+width&&x<=max)){
     writeFileSync('target/oracle-'+n+'.json',JSON.stringify(oracle(parts,n)))
     console.log('SDK fixture',n)
    }
    next+=width
   }
   dispatch()
  })
  dispatch()
 })))
}
if(workerData===true)parentPort.on('message',async ([start,end])=>{
 const data=await block(start,end)
 parentPort.postMessage({start,data},[data.bytes.buffer])
})
else if(import.meta.main)await build(Number(process.argv[2]||1001000))
