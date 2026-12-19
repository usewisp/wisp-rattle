const fs=require('node:fs')
const path=require('node:path')
const {execFileSync}=require('node:child_process')
const wasm=()=>fs.readFileSync('target/verify.wasm').toString('base64')

// This function runs unchanged in a fresh Node child or Chromium page.
async function measure({fixture,code}){
  const t=()=>performance.now()
  let first,check,load_ms,linear_bytes,parse_ms,api
  if(code){
    const raw=Uint8Array.from(atob(code),c=>c.charCodeAt(0))
    const start=t()
    const {instance:{exports:e}}=await WebAssembly.instantiate(raw)
    load_ms=t()-start
    api=e
    fixture.packed.forEach((x,i)=>{
      const ptr=e.reserve(i,x.length)
      new Uint8Array(e.memory.buffer,ptr,x.length).set(x)
    })
    const before=t()
    if(!e.parse())throw Error('key')
    const parsed=t()
    if(!e.check())throw Error('cold Wasm')
    first=t()-before
    parse_ms=parsed-before
    check=()=>e.check()
    linear_bytes=e.memory.buffer.byteLength
  }else{
    const {vk,signals,proof}=fixture
    if(globalThis.curve_bn128)throw Error('curve already initialized')
    check=()=>globalThis.snarkjs.groth16.verify(vk,signals,proof)
    const start=t()
    if(!await check())throw Error('cold snarkjs')
    first=t()-start
    linear_bytes=globalThis.curve_bn128?.tm.memory.buffer.byteLength
  }
  // Two untimed repetitions before sampling the initialized verifier.
  for(let i=0;i<2;i++)if(!await check())throw Error('warmup')
  const warm_ms=[]
  for(let i=0;i<5;i++){
    const start=t()
    const ok=await check()
    warm_ms.push(t()-start)
    if(!ok)throw Error('warm')
  }
  let prepare_ms,prepared_ms
  if(api){
    const start=t()
    if(!api.prepare())throw Error('prepare')
    prepare_ms=t()-start
    prepared_ms=[]
    for(let i=0;i<7;i++){
      const before=t()
      const ok=api.check_prepared()
      const elapsed=t()-before
      if(!ok)throw Error('prepared')
      if(i>=2)prepared_ms.push(elapsed)
    }
    linear_bytes=api.memory.buffer.byteLength
  }
  return {cold_ms:first,load_ms,parse_ms,warm_ms,prepare_ms,prepared_ms,linear_bytes,
    workers:globalThis.curve_bn128?.tm.concurrency}
}
async function child(){
  const {fixture,impl}=JSON.parse(fs.readFileSync(0))
  if(impl==='snarkjs')globalThis.snarkjs=require('snarkjs')
  const metrics=await measure({fixture,code:impl==='wasm'?wasm():null})
  metrics.peak_rss_kib=Number(fs.readFileSync('/proc/self/status','utf8').match(/VmHWM:\s+(\d+)/)[1])
  console.log(JSON.stringify(metrics))
  await globalThis.curve_bn128?.terminate()
}
async function browserRun(fixture,impl){
  const {browser,page}=await require('./browser.cjs').launch()
  try{
    if(impl==='snarkjs')await page.addScriptTag({path:path.join(path.dirname(require.resolve('snarkjs')),'snarkjs.min.js')})
    const result=await page.evaluate(measure,{fixture,code:impl==='wasm'?wasm():null})
    const cdp=await browser.newBrowserCDPSession()
    const {processInfo}=await cdp.send('SystemInfo.getProcessInfo')
    const rss=processInfo.filter(p=>p.type==='renderer').map(p=>{
      const s=fs.readFileSync('/proc/'+p.id+'/status','utf8')
      return Number(s.match(/VmHWM:\s+(\d+)/)[1])
    })
    if(!rss.length)throw Error('no renderer')
    result.peak_rss_kib=Math.max(...rss)
    result.version=browser.version()
    return result
  }finally{await browser.close()}
}
async function run(){
  const {generate}=require('./fixtures.cjs')
  const {pack}=require('./verify.mjs')
  const {groups}=await generate()
  await globalThis.curve_bn128?.terminate()
  const data={node:process.version,snarkjs:'0.7.6',wasm_bytes:fs.statSync('target/verify.wasm').size,runs:[]}
  for(const {vk,signals,proof} of groups){
    const fixture={vk,signals,proof,packed:pack(vk,signals,proof).map(x=>[...x])}
    for(const host of ['node','chromium']){
      for(const impl of ['wasm','snarkjs']){
        const samples=[]
        for(let i=0;i<5;i++){
          const metrics=host==='node'?JSON.parse(execFileSync(process.execPath,[__filename,'child'],{input:JSON.stringify({fixture,impl})})):await browserRun(fixture,impl)
          samples.push(metrics)
        }
        console.log(host,impl,signals.length,samples[0])
        data.runs.push({host,impl,signals:signals.length,samples})
        fs.writeFileSync('measurements/hosts.json',JSON.stringify(data,null,2)+'\n')
      }
    }
  }
}
;(process.argv[2]==='child'?child():run()).catch(e=>{console.error(e);process.exit(1)})
