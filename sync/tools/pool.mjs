import {createRequire} from 'node:module'
import {dirname,join} from 'node:path'
import {randomBytes} from 'node:crypto'
import assert from 'node:assert/strict'
export const require=createRequire(import.meta.url)
export const dist=dirname(require.resolve('privacycash'))
export const codec=join(dist,'../../../src/note-codec.mjs')
assert.equal(require(join(dist,'../package.json')).version,'1.2.3')
export const {EncryptionService}=require(join(dist,'utils/encryption.js'))
const nacl=require('tweetnacl')
export const {PublicKey}=require('@solana/web3.js')
export const {installNoteCodec,NATIVE_MINT}=require(codec)
export function identity(seed){
 const sig=Buffer.from(nacl.sign.detached(Buffer.from('Privacy Money account sign in'),nacl.sign.keyPair.fromSeed(Buffer.alloc(32,seed)).secretKey))
 const service=new EncryptionService()
 service.deriveEncryptionKeyFromSignature(sig)
 return {sig,service}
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
