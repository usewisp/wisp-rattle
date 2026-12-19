const {chromium} = require('playwright')
const {readFileSync:read, writeFileSync:write} = require('node:fs')
const {execFileSync,spawnSync} = require('node:child_process')
const {dirname,join} = require('node:path')
const os = require('node:os')
const assert = require('node:assert/strict')
const {createHash} = require('node:crypto')
const hashOnly = process.argv.includes('--hash-only')
const binary = process.env.CHROME || join(os.homedir(),'.cache/ms-playwright/chromium-1243/chrome-linux64/chrome')
const pkg = dirname(require.resolve('@lightprotocol/hasher.rs/package.json'))

function notes(n) {
  const p=21888242871839275222246405745257275088548364400416034343698204186575808495617n
  const input=createHash('shake256',{outputLength:128*n}).update('note benchmark 1').digest()
  for(let i=0;i<4*n;i++){
    const pos=i*32
    let x=BigInt('0x'+input.subarray(pos,pos+32).toString('hex'))%p
    if (i<16) x=[0n,1n,p-1n,11111111111111111111111111111112n][Math.floor(i/4)]
    for(let j=0;j<32;j++,x>>=8n) input[pos+j]=Number(x&255n)
  }
  return input
}

async function main(){
  const input=notes(1024)
  const native={samples:{},median:{}}
  let oracle
  for(const [label,path] of [['Rattle','out/poseidon'],['rustc','out/rust-native']]) {
    const {status,stdout,stderr}=spawnSync(path,['--raw'],{input})
    assert.equal(status,0,stderr.toString())
    if(oracle) assert.deepEqual(stdout,oracle)
    else oracle=stdout
    const {n,batch_ns}=JSON.parse(stderr)
    assert.equal(n,input.length/128)
    native.samples[label]=batch_ns.map(ns=>ns/n/1000)
    native.median[label]=native.samples[label].toSorted((a,b)=>a-b)[2]
  }
  const files = new Map([
    ['/',read('index.html')],['/page.js',read('page.js')],
    ['/bn.js',read(require.resolve('bn.js'))],
    ['/light.js',read(join(pkg,'dist/browser-fat/umd/index_browser_fat.js'))],
    ['/notes',input],['/native-hashes',oracle]
  ])
  const modules={}
  for(const name of hashOnly?['poseidon']:['poseidon','groth16']) {
    for(const item of [name+'.data',name+'.wasm','rust-'+name+'.wasm',name]) {
      const data=read('out/'+item)
      modules[item]={bytes:data.length,sha256:createHash('sha256').update(data).digest('hex')}
      if(item!==name) files.set('/'+item,data)
    }
  }
  let f,browser
  try {
    if(!hashOnly) {
      f=await require('./fixture.cjs')()
      files.set('/squares',f.input)
      files.set('/native-proof',execFileSync('out/groth16',{input:f.input}))
    }
    browser=await chromium.launch({headless:true,executablePath:binary,args:['--disable-background-networking','--disable-dev-shm-usage']})
    const context=await browser.newContext({offline:true,serviceWorkers:'block',viewport:{width:1100,height:850}})
    const page=await context.newPage()
    page.on('pageerror',e=>console.error(e))
    await page.route('**/*',route=>{
      const url=new URL(route.request().url())
      const path=url.pathname
      if(url.origin!=='https://bench.invalid'||!files.has(path)) return route.abort()
      const contentType=path==='/'?'text/html':path.endsWith('.js')?'text/javascript':path.endsWith('.wasm')?'application/wasm':'application/octet-stream'
      return route.fulfill({contentType,body:files.get(path)})
    })
    await page.goto('https://bench.invalid/'+(hashOnly?'?hash-only':''))
    const result=await page.evaluate(()=>window.finished)
    assert(result?.hash?.n === input.length/128)
    result.native=native
    if(f) {
      const {signals,proof}=result.prover
      assert.deepEqual(signals,[f.signal])
      assert(await f.verify(signals,proof))
      result.prover.verified=true
      await page.locator('#check').evaluate(el=>el.textContent='snarkjs verified the proof and the public signal matched the final square.')
    }
    result.environment={chromium:browser.version(),node:process.version,cpu:os.cpus()[0].model,os:os.release(),light:require('@lightprotocol/hasher.rs/package.json').version}
    const stem=hashOnly?'out/hash-only':'out/results'
    await page.screenshot({path:stem+'.png',fullPage:true})
    write(stem+'.json',JSON.stringify({...result,modules},null,2)+'\n')
    console.log(JSON.stringify(result))
  } finally {
    await browser?.close()
    await f?.close()
  }
}
main().catch(err=>{console.error(err);process.exitCode=1})
