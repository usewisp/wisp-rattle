// Open the exact file:// page offline. Keep the synthetic fixture in the tab.
const {chromium}=require('playwright')
const {readFileSync:read,writeFileSync:write}=require('node:fs')
const {pathToFileURL}=require('node:url')
const {createHash}=require('node:crypto')
const os=require('node:os')
const assert=require('node:assert/strict')
const hash=bytes=>createHash('sha256').update(bytes).digest('hex')
const save=(name,x)=>write('out/'+name+'.json',JSON.stringify(x,null,2)+'\n')
const medians=x=>Object.fromEntries(Object.entries(x.results).map(([k,v])=>[k,Number(v.median.toFixed(2))]))

async function experiments(page) {
  for(const name of ['baseline','flags','stack','calls','product','vectors']) {
    await page.evaluate(([name,bytes])=>{assets[name]=bytes},[name,read('out/'+name+'.wasm').toString('base64')])
  }
  // Sample each engine on the page thread so CDP sees the Wasm frames.
  const session=await page.context().newCDPSession(page)
  await session.send('Profiler.enable')
  await session.send('Profiler.setSamplingInterval',{interval:500})
  await page.evaluate(()=>{window.ref={};window.workerLimit=4})
  for(const name of ['rust','baseline','rattle']) {
    await page.evaluate(async name=>{window.engine=await pool(name,cached,1,true)},name)
    await session.send('Profiler.start')
    const sample=await page.evaluate(()=>checked(cached,engine,ref))
    const {profile}=await session.send('Profiler.stop')
    const hot=profile.nodes.filter(n=>n.hitCount).map(n=>[n.callFrame.functionName,n.hitCount]).sort((a,b)=>b[1]-a[1])
    save('profile-'+name,{sample,hot})
    await page.evaluate(()=>engine.close())
  }
  await page.evaluate(()=>curve_bn128.terminate())
  await session.detach()
  for(const [file,lanes] of [['variants',['rust','baseline','flags','stack','calls','product']],['vectors',['rust','calls','vectors']]]) {
    const result=await page.evaluate(lanes=>measure(cached,4,lanes),lanes)
    save(file,result)
    console.error(file,medians(result))
  }
}

async function main(){
  const browser=await chromium.launch({headless:true,executablePath:process.env.CHROME,
    args:['--disable-background-networking','--disable-dev-shm-usage']})
  try {
    const page=await browser.newPage({offline:true,viewport:{width:1100,height:940}})
    page.on('console',m=>console.error(m.text().slice(0,200)))
    page.on('pageerror',e=>console.error(e.message))
    await page.goto(pathToFileURL('race3/index.html').href)
    const start=Date.now()
    const fixture=await page.evaluate(async()=>{
      const {z,witness}=await setup()
      const view=new DataView(z.buffer,z.byteOffset,z.length)
      let header,coefficients
      for(let pos=12;pos<z.length;) {
        const tag=view.getUint32(pos,true),len=Number(view.getBigUint64(pos+4,true))
        pos+=12
        if(tag===2) header=[72,76,80].map(off=>view.getUint32(pos+off,true))
        if(tag===4) coefficients=view.getUint32(pos,true)
        pos+=len
      }
      return {header,coefficients,parameters:z.length,witness:witness.length}
    })
    assert.deepEqual(fixture.header,[33862,7,65536])
    const modules={}
    for(const name of ['staged','staged.wasm','staged.data','rust-groth16.wasm']) {
      const bytes=read('out/'+name)
      modules[name]={length:bytes.length,sha256:hash(bytes)}
    }
    const report={cpu:os.cpus()[0].model,os:os.release(),node:process.version,chromium:browser.version(),
      setup_ms:Date.now()-start,fixture,modules,runs:[]}
    console.error('Setup',fixture)
    for(const limit of [4,0,1,2,8]) {
      const result=await page.evaluate(limit=>race(limit),limit)
      report.runs.push(result)
      save('race3',report)
      console.error(result.limit,medians(result))
      if(!limit || limit===4) await page.screenshot({path:'out/race3-'+result.limit+'.png',fullPage:true})
    }
    if(process.argv.includes('--experiments')) await experiments(page)
    console.log(JSON.stringify(report.runs.map(x=>[x.limit,medians(x)])))
  } finally {await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
