// Ephemeral oracle for the integration test. Send only to the test's pipe.
import {join,dirname} from 'node:path'
import {identity,legacy,frame,dist,codec,installNoteCodec,NATIVE_MINT,require,PublicKey} from './pool.mjs'
import assert from 'node:assert/strict'
const {recoverSdkNotes}=require(join(dirname(codec),'sdk-recovery.mjs'))
const {PROGRAM_ID}=require(join(dist,'utils/constants.js'))
const {MerkleTree}=require(join(dist,'utils/merkle_tree.js'))
const hasher=await require('@lightprotocol/hasher.rs').WasmFactory.getInstance()
const {sig,service}=identity(),other=identity().service
const read=installNoteCodec(service)
const records=[],leaves=[],matches=[],spent=new Set()
const mint=NATIVE_MINT
for(let i=0;i<37;i++){
 const owner=i%3===0?other:service
 const amount=i===4?0:100+i
 const text=[amount,123456000+i,42,mint].join('|')
 const row=i===1||i===2?legacy(owner,i,amount,42,mint):i%2===0?owner.encryptDecryptedDoNotUse(text):owner.encrypt(text)
 records.push(row.toString('hex'))
 const note=await owner.decryptUtxo(row,hasher)
 leaves.push(note.getCommitment())
 if(owner===service){
  note.index=i
  const n=await note.getNullifier()
  const slot=i%5
  if(slot<2){
   const seed=Buffer.from('nullifier'+slot)
   const be=Buffer.from(BigInt(n).toString(16).padStart(64,'0'),'hex')
   spent.add(PublicKey.findProgramAddressSync([seed,be],PROGRAM_ID)[0].toString())
  }
  matches.push([i,n,slot])
 }
}
const oracle=await recoverSdkNotes({
 service:read,hasher,pageSize:9,
 fetchRange:async(a,b)=>({encrypted_outputs:records.slice(a,b),hasMore:b<records.length}),
 resolveIndices:async group=>group.map(x=>records.indexOf(x)),
 readAccounts:async group=>group.map(x=>spent.has(x.toString())?{owner:PROGRAM_ID}:null),
 checkpoint:async()=>{}
})
assert(oracle.providerComplete)
const tree=new MerkleTree(26,hasher,leaves)
const batch=Buffer.concat(records.map((s,i)=>frame(i,Buffer.from(s,'hex'))))
const invalid=[service.encrypt('1|not-decimal|2|'+mint),service.encrypt('01|0|1|'+mint),service.encrypt('a'.repeat(256)),service.encryptDecryptedDoNotUse('b'.repeat(300)),legacy(service,3,1,0,mint)]
for(const row of invalid)await assert.rejects(read.decryptUtxo(row,hasher),e=>e.wispOwnedNote===true)
console.log(sig.toString('hex'))
console.log(batch.toString('hex'))
console.log(invalid.map(x=>x.toString('hex')).join(' '))
console.log(leaves.join(' '))
console.log(tree.root(),oracle.balanceLamports)
for(const [i,n,slot] of matches)console.log(i,n,slot,...tree.path(i).pathElements)
