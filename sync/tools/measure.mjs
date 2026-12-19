import {require,dist,codec,identity,PublicKey,NATIVE_MINT} from './pool.mjs'
import {writeFileSync,readFileSync,appendFileSync} from 'node:fs'
import {join,dirname} from 'node:path'
import {homedir} from 'node:os'
import {spawn} from 'node:child_process'
import assert from 'node:assert/strict'
import {run} from './bench-host.mjs'
const paths={
  PROGRAM_ID:join(dist,'utils/constants.js'),PublicKey:'@solana/web3.js',
  NATIVE_MINT:codec,installNoteCodec:codec,EncryptionService:join(dist,'utils/encryption.js'),
  WasmFactory:'@lightprotocol/hasher.rs',Buffer:'buffer',
  recoverSdkNotes:join(dirname(codec),'sdk-recovery.mjs')
}
const sdk=Object.fromEntries(Object.entries(paths).map(([k,v])=>[k,require(v)[k]]))
const {PROGRAM_ID}=sdk
const wasm='wasm/target/wasm32-unknown-unknown/release/wisp_sync_wasm.wasm'
async function browser(input){
 const bundle=await require('esbuild').build({
   stdin:{contents:Object.entries(paths).map(([k,v])=>'import {'+k+'} from '+JSON.stringify(v)).join('\n')+
   `\nimport {run} from './tools/bench-host.mjs'
   ${input.kind==='sdk'?'const sync=null':"import {sync} from './sync.mjs'"}
   globalThis.execute=x=>run(x,{${Object.keys(paths)}},sync)`,resolveDir:process.cwd()},
   nodePaths:[dirname(dirname(dist))],bundle:true,write:false,platform:'browser',
   define:{global:'global',Buffer:'Buffer',process:'process'},
   external:['node:worker_threads'],
   inject:[require.resolve('node-stdlib-browser/helpers/esbuild/shim')],
   plugins:[require('node-stdlib-browser/helpers/esbuild/plugin')({...require('node-stdlib-browser'),buffer:require.resolve('buffer/')})]
 })
 const b=await require('playwright').chromium.launch({
  executablePath:join(homedir(),'.cache/ms-playwright/chromium-1243/chrome-linux64/chrome'),
  headless:true,args:['--disable-background-networking','--disable-component-update','--host-resolver-rules=MAP * ~NOTFOUND']
 })
 try{
  const page=await b.newPage({offline:true})
  await page.goto(new URL('offline.html',import.meta.url).href)
  await page.addScriptTag({content:bundle.outputFiles[0].text})
  const {bytes,signature,module,...meta}=input
  await page.evaluate(n=>{globalThis.feed=new Uint8Array(n)},bytes.length)
  for(let p=0;p<bytes.length;p+=524288){
   await page.evaluate(([p,s])=>feed.set(Uint8Array.fromBase64(s),p),[p,bytes.subarray(p,p+524288).toString('base64')])
  }
  const res=await page.evaluate(async ([meta,sig,w])=>execute({...meta,bytes:feed,signature:Uint8Array.from(sig),
   module:w?await WebAssembly.compile(Uint8Array.fromBase64(w)):null}),[meta,[...signature],module?readFileSync(wasm,'base64'):null])
  const cdp=await b.newBrowserCDPSession()
  const {processInfo}=await cdp.send('SystemInfo.getProcessInfo')
  const peakKiB=Math.max(...processInfo.filter(p=>p.type==='renderer').map(({id})=>{
    try{return +/^VmHWM:\s+(\d+)/m.exec(readFileSync('/proc/'+id+'/status','utf8'))[1]}catch{return 0}
  }))
  assert(peakKiB)
  return {...res,peakKiB,version:b.version()}
 }finally{await b.close()}
}
function verify(result,oracle,kind){
 const expected=oracle.notes.filter(o=>o.slot===-1)
 const balances={[NATIVE_MINT]:expected.reduce((s,o)=>s+BigInt(o.amount),0n).toString()}
 assert.equal(result.count,oracle.count)
 assert.equal(result.root,oracle.root)
 assert.deepEqual(result.balances,balances)
 assert.equal(result.notes.length,expected.length)
 result.notes.forEach((note,i)=>{
   for(const field of ['mint','amount','index','commitment','pathElements','pathIndices',
    ...kind==='sdk'?[]:['version','blinding','nullifier']]){
     assert.deepEqual(note[field],expected[i][field],field)
   }
 })
}
async function sample(host,kind,n,rep,base,snapshot,profile){
 const oracle=JSON.parse(readFileSync('target/oracle-'+n+'.json'))
 const accounts={}
 for(const o of oracle.notes){
   const be=Buffer.from(BigInt(o.nullifier).toString(16).padStart(64,'0'),'hex')
   for(const i of [0,1]){
     const a=PublicKey.findProgramAddressSync([Buffer.from('nullifier'+i),be],PROGRAM_ID)[0]
     accounts[a]=i===o.slot?{owner:String(PROGRAM_ID)}:null
   }
 }
 const bytes=readFileSync('target/range-'+base+'-'+n+'.bin')
 const input={bytes,base,oracle,signature:identity(1).sig,accounts,snapshot,kind,profile,
  module:kind==='sdk'?null:await WebAssembly.compile(readFileSync(wasm))}
 global.gc()
 const row=host==='node'?{...await run(input,sdk,kind==='sdk'?null:(await import('../sync.mjs')).sync),
    peakKiB:process.resourceUsage().maxRSS,version:process.version}:await browser(input)
 const {log,result,saved,...metrics}=row
 verify(result,oracle,kind)
 assert.equal(log[0].from,base)
 if(kind==='sync')assert.equal(row.identifying,0)
 const name=[host,kind,n,rep,profile?'paced':'virtual'].join('-')
 writeFileSync('target/'+name+'.json',JSON.stringify(log))
 const summary={host,kind,n,rep,base,profile,root:oracle.root,notes:result.notes.length,balances:result.balances,...metrics}
 appendFileSync('measurements/raw.jsonl',JSON.stringify(summary)+'\n')
 console.error(name,Math.round(metrics.spendTime),metrics.requests)
 return saved
}
function child(args,snapshot){
 return new Promise((resolve,reject)=>{
  const sub=spawn(process.execPath,['--expose-gc','tools/measure.mjs','child',...args],{stdio:['ignore','ignore','inherit','ipc']})
  sub.send(snapshot??null)
  let saved
  sub.on('message',x=>saved=x)
  sub.on('exit',c=>c===0&&saved?resolve(saved):reject(Error('sample failed '+c)))
 })
}
const [mode,host,kind,size,rep,base,pace]=process.argv.slice(2)
if(mode==='child'){
 const snapshot=await new Promise(resolve=>process.once('message',resolve))
 const saved=await sample(host,kind,+size,+rep,+base,snapshot??undefined,pace?{ms:50,mbps:50}:undefined)
 process.send(saved)
}else{
 for(let r=Number(process.env.FIRST||1);r<=Number(rep||5);r++){
   const saved=await child([host,kind,size,r,0,base||''])
   await child([host,kind,+size+1000,r,size,base||''],saved)
 }
}
