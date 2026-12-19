import {createRequire} from 'node:module'
import {dirname,join} from 'node:path'
import {randomInt,randomBytes} from 'node:crypto'
import assert from 'node:assert/strict'
export const require=createRequire(import.meta.url)
export const dist=dirname(require.resolve('privacycash'))
export const codec=join(dist,'../../../src/note-codec.mjs')
assert.equal(require(join(dist,'../package.json')).version,'1.2.3')
export const {EncryptionService}=require(join(dist,'utils/encryption.js'))
const nacl=require('tweetnacl')
export const {PublicKey}=require('@solana/web3.js')
export const {installNoteCodec,NATIVE_MINT}=require(codec)
export function identity(){
 const sig=Buffer.from(nacl.sign.detached(Buffer.from('Privacy Money account sign in'),nacl.sign.keyPair().secretKey))
 const service=new EncryptionService()
 service.deriveEncryptionKeyFromSignature(sig)
 return {sig,service}
}
export function frame(i,record){
 const out=Buffer.alloc(record.length+8)
 out.writeUInt32LE(i)
 out.writeUInt32LE(record.length,4)
 record.copy(out,8)
 return out
}
export function legacy(service,layout,amount,index,mint){
 const x=Buffer.alloc(80)
 x.write('WiSP')
 x[4]=layout
 x.writeBigUInt64LE(BigInt(amount),5)
 randomBytes(31).copy(x,13)
 x.writeUInt32LE(index,44)
 new PublicKey(mint).toBuffer().copy(x,48)
 return service.encrypt(x)
}
export function pool(){
 const {sig,service}=identity(), other=identity().service
 const chunks=[],owned=[], sizes=[]
 let length=0,v1=0
 for(let i=0;i<100000;i++){
  const mine=i%853===7&&i<10000 || i>=10000&&(i-10000)%2503===0
  const writer=mine?service:other
  const j=owned.length
  const amount=mine&&j%12===5?0:randomInt(1,1e10)
  const index=mine?i+2:i
  const mintAddress=mine&&j%12===4?'EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v':NATIVE_MINT
  const blinding=mine&&j%12===6?'123456789012345678901234567890':String(randomInt(1e9))
  const note={amount,blinding,index,mintAddress}
  let output
  if(mine&&[1,2].includes(j%12))output=legacy(writer,j%12,amount,index,mintAddress)
  else if(mine?j%4===0:i%10===0){output=writer.encryptUtxoDecryptedDoNotUse(note);v1++}
  else output=writer.encryptUtxo(note)
  if(mine)owned.push(i)
  const item=frame(i,output)
  chunks.push(item);length+=item.length
  if(i===9999||i===99999)sizes.push({n:i+1,length,v1,owned:[...owned]})
 }
 return {sig,bytes:Buffer.concat(chunks),sizes}
}
