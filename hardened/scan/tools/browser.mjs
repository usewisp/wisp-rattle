import {require,dist,codec} from './pool.mjs'
import {workerPool} from './workers.mjs'
import {engine,runtime} from './runtime.mjs'
import {readFileSync} from 'node:fs'
import {join,dirname} from 'node:path'
import {homedir} from 'node:os'
let bundle
async function sdk(){
 const result=await require('esbuild').build({
  stdin:{contents:`
  import {EncryptionService} from ${JSON.stringify(join(dist,'utils/encryption.js'))}
  import {installNoteCodec} from ${JSON.stringify(codec)}
  import {PublicKey} from '@solana/web3.js'
  import {WasmFactory} from '@lightprotocol/hasher.rs'
  globalThis.ref=async sig=>{
   const service=installNoteCodec(new EncryptionService())
   service.deriveEncryptionKeyFromSignature(Buffer.from(sig))
   return {service,PublicKey,hasher:await WasmFactory.getInstance()}
  }`,resolveDir:dist},
  nodePaths:[dirname(dirname(dist))],bundle:true,write:false,platform:'browser',
  define:{global:'global',Buffer:'Buffer',process:'process'},
  inject:[require.resolve('node-stdlib-browser/helpers/esbuild/shim')],
  plugins:[require('node-stdlib-browser/helpers/esbuild/plugin')({...require('node-stdlib-browser'),buffer:require.resolve('buffer/')})]
 })
 return result.outputFiles[0].text
}
export async function browserRun(mode,input){
 if(mode==='sdk')bundle??=await sdk()
 const browser=await require('playwright').chromium.launch({
  executablePath:join(homedir(),'.cache/ms-playwright/chromium-1243/chrome-linux64/chrome'),
  headless:true,args:['--disable-background-networking','--disable-component-update','--host-resolver-rules=MAP * ~NOTFOUND']
 })
 try{
  const page=await browser.newPage({offline:true})
  page.on('pageerror',e=>console.error(e.message))
  await page.goto(new URL('offline.html',import.meta.url).href)
  if(mode==='sdk')await page.addScriptTag({content:bundle})
  await page.addScriptTag({content:[engine,runtime,workerPool].join('\n')})
  await page.evaluate(n=>{globalThis.input=new Uint8Array(n)},input.length)
  for(let p=0;p<input.length;p+=262144){
   await page.evaluate(([p,s])=>input.set(Uint8Array.fromBase64(s),p),[p,input.subarray(p,p+262144).toString('base64')])
  }
  const wasm=mode==='sdk'?'':readFileSync('wasm/target/wasm32-unknown-unknown/release/wisp_scan_wasm.wasm','base64')
  const result=await page.evaluate(([mode,wasm])=>globalThis.runtime(mode,input.subarray(64),input.slice(0,64),Uint8Array.fromBase64(wasm),globalThis.engine,globalThis.workerPool,globalThis.ref),[mode,wasm])
  const cdp=await browser.newBrowserCDPSession()
  const {processInfo}=await cdp.send('SystemInfo.getProcessInfo')
  const peakKiB=Math.max(...processInfo.filter(p=>p.type==='renderer').map(({id})=>{
   try{return +/^VmHWM:\s+(\d+)/m.exec(readFileSync('/proc/'+id+'/status','utf8'))[1]}catch{return 0}
  }))
  if(!peakKiB)throw Error('renderer peak unavailable')
  return {...result,peakKiB,version:browser.version()}
 }finally{await browser.close()}
}
