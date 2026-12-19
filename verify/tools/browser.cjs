const path=require('node:path')
const fs=require('node:fs')
const {chromium}=require('playwright')
async function launch(){
  const browser=await chromium.launch({executablePath:path.join(process.env.HOME,'.cache/ms-playwright/chromium-1243/chrome-linux64/chrome'),headless:true,args:['--disable-background-networking']})
  const page=await browser.newPage()
  await page.route('**/*',r=>r.abort())
  return {browser,page}
}
async function replay({wasm,groups}){
  const {instance:{exports:e}}=await WebAssembly.instantiate(Uint8Array.from(wasm))
  const put=(which,x)=>{
    const ptr=e.reserve(which,x.length)
    new Uint8Array(e.memory.buffer,ptr,x.length).set(x)
  }
  let correct=0,accepted=0
  for(const {key,cases} of groups){
    put(0,key)
    if(!e.parse() || !e.prepare())throw Error('key rejected')
    for(const {signals,proof,expected} of cases){
      put(1,signals)
      put(2,proof)
      const got=!!e.check()
      if(got!==expected || !!e.check_prepared()!==expected)throw Error('Wasm mismatch at '+correct)
      correct++
      if(got)accepted++
    }
  }
  return {correct,accepted,linear_bytes:e.memory.buffer.byteLength}
}
async function compare(groups){
  const data={wasm:[...fs.readFileSync('target/verify.wasm')],groups:groups.map(g=>({key:[...g.key],cases:g.cases.map(c=>({signals:[...c.signals],proof:[...c.proof],expected:c.expected}))}))}
  const {createVerifier}=require('./verify.mjs')
  for(const {vk,signals,proof} of groups){
    for(const prepared of [false,true]){
      const verify=await createVerifier(Uint8Array.from(data.wasm),vk,{prepared})
      if(!verify(signals,proof)||verify(signals.slice(1),proof)||verify(signals,{...proof,pi_a:proof.pi_c}))throw Error('JS adapter')
    }
  }
  const node=await replay(data)
  console.log('node',node)
  const {browser,page}=await launch()
  try{
    const url='data:text/javascript;base64,'+fs.readFileSync('tools/verify.mjs').toString('base64')
    const {vk,signals,proof}=groups[3]
    await page.evaluate(async ({url,vk,signals,proof,wasm})=>{
      const {createVerifier}=await import(url)
      const verify=await createVerifier(Uint8Array.from(wasm),vk)
      if(!verify(signals,proof)||verify(signals.slice(1),proof))throw Error('browser adapter')
    },{url,vk,signals,proof,wasm:data.wasm})
    const chromium=await page.evaluate(replay,data)
    console.log('chromium',chromium)
    return {node,chromium}
  }finally{await browser.close()}
}
module.exports={compare,launch}
