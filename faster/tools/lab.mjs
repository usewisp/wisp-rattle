import {launch} from './browser.mjs';
import {readFileSync as read,writeFileSync as write} from 'node:fs';
import assert from 'node:assert/strict';
const [mode='profile',name='current',count='1',runs='3']=process.argv.slice(2);
const browser=await launch();
try{
 const page=await browser.newPage();
 const files={'/z':'../../ref/circuit2.zkey','/w':'run/test.wtns','/prover.mjs':'wasm/prover.mjs','/pool.mjs':name==='previous'?'e2e/browser/previous.mjs':'e2e/browser/pool.mjs','/snark.js':'node_modules/snarkjs/build/snarkjs.js','/previous':'run/previous.wasm','/stages':'run/stages.wasm','/profile':'run/profile.wasm','/current':process.env.MODULE || 'wasm/target/wasm32-unknown-unknown/release/wisp_wasm.wasm'};
 await page.route('**/*',route=>{
  const path=new URL(route.request().url()).pathname;
  if(path!=='/'&&!files[path])return route.abort();
  return route.fulfill({headers:name.endsWith('-sab')?{'Cross-Origin-Opener-Policy':'same-origin','Cross-Origin-Embedder-Policy':'require-corp'}:{},contentType:path==='/'?'text/html':path.endsWith('js')?'text/javascript':'application/octet-stream',body:path==='/'?'<!DOCTYPE html><title>Proof</title>':read(files[path])});
 });
 page.on('pageerror',e=>console.error(e.message));
 await page.goto('https://bench.test/');
 await page.evaluate(async count=>{
  Object.defineProperty(navigator,'hardwareConcurrency',{value:+count});
  window.bytes=async f=>new Uint8Array(await (await fetch('/'+f)).arrayBuffer());
  window.load=async f=>WebAssembly.compile(await bytes(f));
  window.Prover=(await import('/prover.mjs')).Prover;
  window.setup=async f=>{
   window.p=new Prover(await load(f));
   p.put(0,await bytes('z'));p.put(1,await bytes('w'));p.prepare();
  };
 },count);
 const result={chromium:browser.version(),name,count:+count};
 if(mode==='paired'){
  const variants=['tables','columns','radix29','special-square','lazy','mixed','plan-radix29','plan-radix29,glv'];
  for(const f of variants)files['/'+f]='run/'+f+'.wasm';
  result.data=await page.evaluate(async({variants,expected})=>{
   const z=await bytes('z'),w=await bytes('w');
   const scalar=n=>Uint8Array.from({length:32},(_,i)=>Number(n>>BigInt(i*8)&255n));
   const r=scalar(123456789n),s=scalar(21888242871839275222246405745257275088548364400416034343698204186575808495617n-987654321n);
   const data={},modules={};
   for(const f of variants){
    modules[f]=await load(f);
    data[f]=[];
   }
   for(let round=0;round<4;round++){
    for(const f of variants){
     const a=new Prover(modules[f]);
     a.put(0,z);a.put(1,w);a.prepare();
     const micro=[];
     for(let k=0;k<3;k++){
      a.api.micro(10000,k);
      const start=performance.now();
      a.api.micro(500000,k);
      micro.push((performance.now()-start)*2);
     }
     const start=performance.now();
     const proof=a.compute(r,s);
     const elapsed=performance.now()-start;
     for(const key in expected)if(new TextDecoder().decode(proof[key])!==expected[key])throw Error(f);
     if(round)data[f].push([...micro,elapsed]);
    }
    variants.reverse();
   }
   return data;
  },{variants,expected:JSON.parse(read('run/expected.json'))});
  for(const [key,v] of Object.entries(result.data)){
    console.log(key,v[0].map((_,i)=>v.map(x=>x[i]).sort((a,b)=>a-b)[1]));
  }
 }
 if(mode==='trial'){
  await page.evaluate(async()=>{await setup('current')});
  Object.assign(result,await page.evaluate(async({layout,runs,expected})=>{
   const now=()=>performance.now();
   const median=v=>[...v].sort((a,b)=>a-b)[Math.floor(v.length/2)];
   const micro=[];
   for(let kind=0;kind<3;kind++){
    const t=[];
    for(let j=0;j<6;j++){
     const start=now();
     p.api.micro(300000,kind);
     if(j)t.push((now()-start)/.3);
    }
    micro.push(median(t));
   }
   const start=now();
   if(!p.api.tables(layout,false))throw Error('tables');
   const build_ms=now()-start;
   const table=p.read(p.api.dump_tables());
   const scalar=n=>Uint8Array.from({length:32},(_,i)=>Number(n>>BigInt(i*8)&255n));
   const r=scalar(123456789n),s=scalar(21888242871839275222246405745257275088548364400416034343698204186575808495617n-987654321n);
   function check(){
    const data=p.compute(r,s);
    for(const k in expected)if(new TextDecoder().decode(data[k])!==expected[k])throw Error('byte mismatch '+k);
   }
   check();
   let reload_ms=0;
   if(table.length){
    const dir=await navigator.storage.getDirectory();
    const file=await dir.getFileHandle('cache',{create:true});
    const sink=await file.createWritable();await sink.write(table);await sink.close();
    p.prepare();
    const t=now();
    const data=new Uint8Array(await (await file.getFile()).arrayBuffer());
    p.put(7,data);
    if(!p.api.tables(layout,true))throw Error('cache');
    reload_ms=now()-t;
   }
   const samples=[];
   for(let i=0;i<runs;i++){const t=now();check();samples.push(now()-t)}
   return {micro,build_ms,table_mib:table.length/1048576,reload_ms,samples,prove_ms:median(samples)};
  },{layout:+count,runs:+runs,expected:JSON.parse(read('run/expected.json'))}));
  console.log(JSON.stringify(result));
 }
 if(mode==='matrix'){
  const n=+count;
  const snark=name==='snarkjs';
  const c=await browser.newBrowserCDPSession();
  const processes=async()=> (await c.send('SystemInfo.getProcessInfo')).processInfo.filter(p=>p.type==='renderer');
  const memory=async()=>{
   const rows=[];
   for(const {id} of await processes()){
    try{rows.push(+read('/proc/'+id+'/status','utf8').match(/VmHWM:\s+(\d+)/)[1]/1024)}catch{}
   }
   assert(rows.length,'cannot read renderer high water mark');
   return Math.max(...rows);
  };
  if(snark)await page.addScriptTag({url:'/snark.js'});
  Object.assign(result,await page.evaluate(async ({n,name,snark})=>{
   const z=await bytes('z'),w=await bytes('w');
   const mod=snark?null:await load(name==='previous'?'previous':'current');
   const before=performance.now();
   if(snark){
    window.run=async()=>snarkjs.groth16.prove(z,w);
   }else{
    const {pool}=await import('/pool.mjs');
    const previous=name==='previous';
    const options={split:name==='split',small:name.startsWith('small'),shared:name.endsWith('-sab'),layout:name.startsWith('shift')?2:1};
    const workerPool=await pool(mod,z,n,options);
    const scalar=n=>Uint8Array.from({length:32},(_,i)=>Number(n>>BigInt(i*8)&255n));
    window.run=previous?workerPool:(t,w,fixed)=>workerPool(t,w,fixed?[scalar(123456789n),scalar(21888242871839275222246405745257275088548364400416034343698204186575808495617n-987654321n)]:undefined);
    window.mem=workerPool.memory;
   }
   window.witness=w;
   return {load_ms:performance.now()-before,isolated:crossOriginIsolated};
  },{n,name,snark}));
  result.samples=[];
  const expected=JSON.parse(read('run/expected.json'));
  for(let i=0;i<=+runs;i++){
   const {time,proof,publicSignals,workers,...extra}=await page.evaluate(async({i,snark})=>{
    const t={},start=performance.now();
    const data=await run(t,witness,i===0);
    const time=performance.now()-start;
    const str=v=>snark?JSON.stringify(v,null,1):new TextDecoder().decode(v);
    return {time,proof:str(data.proof),publicSignals:str(data.publicSignals),workers:window.curve_bn128?.tm.workers.length,...t};
   },{i,snark});
   assert.equal(publicSignals,expected.publicSignals);
   if(!i&&!snark)assert.equal(proof,expected.proof);
   if(snark)assert.equal(workers,n);
   if(i)result.samples.push({time,...extra});
   else result.warmup={time,...extra};
   if(i===+runs){
    const path='run/'+name+'-'+count;
    const {mkdirSync}=await import('node:fs');
    mkdirSync(path,{recursive:true});
    write(path+'/proof.json',proof);write(path+'/public.json',publicSignals);
   }
  }
  result.linear_mib=await page.evaluate(async()=>window.mem?(await mem()).map(x=>x/1048576):null);
  result.peak_mib=await memory();
  result.prove_ms=result.samples.map(x=>x.time).sort((a,b)=>a-b)[Math.floor(+runs/2)];
  result.workers=page.workers().length;
  console.log(JSON.stringify(result));
 }
 if(mode==='profile'){
  result.stages=await page.evaluate(async()=>{
   await setup('stages');
   const phases=['eval','nttA','nttB','nttC','makeH','H','B2','C','A','B1','finish'];
   const samples=[];
   for(let j=0;j<4;j++){
    const t={};
    for(let i=0;i<=10;i++){
     const start=performance.now(),windows=p.api.phase(i);
     t[phases[i]]=[performance.now()-start,windows];
    }
    if(j)samples.push(t);
   }
   return samples;
  });
  console.log(result.stages);
  await page.evaluate(async()=>{await setup('profile');for(let i=0;i<5;i++)p.api.phase(i)});
  const c=await page.context().newCDPSession(page);
  await c.send('Profiler.enable');await c.send('Profiler.setSamplingInterval',{interval:150});await c.send('Profiler.start');
  await page.evaluate(()=>{for(let i=5;i<=9;i++)p.api.phase(i)});
  const {profile}=await c.send('Profiler.stop');
  const hits={};
  for(const n of profile.nodes)if(n.hitCount)hits[n.callFrame.functionName]=(hits[n.callFrame.functionName]||0)+n.hitCount;
  result.hits=Object.entries(hits).sort((a,b)=>b[1]-a[1]);
  console.log(result.hits.slice(0,20));
 }
 write('measurements/'+(mode==='profile'?'profile':name+'-'+count)+'.json',JSON.stringify(result,null,2)+'\n');
}finally{await browser.close()}
