import {readFileSync} from 'node:fs'
import {workerPool} from './workers.mjs'
import {engine,runtime} from './runtime.mjs'
const mode=process.argv[2]
const raw=readFileSync(0)
const input=new Uint8Array(raw.buffer,raw.byteOffset,raw.length)
const wasm=mode==='sdk'?null:readFileSync('wasm/target/wasm32-unknown-unknown/release/wisp_scan_wasm.wasm')
const result=await runtime(mode,input.subarray(64),input.slice(0,64),wasm,engine,workerPool,async sig=>{
 const {require,EncryptionService,installNoteCodec,PublicKey}=await import('./pool.mjs')
 const service=installNoteCodec(new EncryptionService())
 service.deriveEncryptionKeyFromSignature(sig)
 return {service,PublicKey,hasher:await require('@lightprotocol/hasher.rs').WasmFactory.getInstance()}
})
console.log(JSON.stringify({...result,peakKiB:process.resourceUsage().maxRSS}))
