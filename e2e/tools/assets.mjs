import {launch} from '../../race/tools/browser.mjs';
import {serve} from './serve.mjs';
import {median} from './stats.mjs';
import {writeFileSync} from 'node:fs';
import assert from 'node:assert/strict';

const {server,url,sizes}=await serve(true);
const browser=await launch();
const out={sizes,trials:{},medians:{}};
try {
  const p=await browser.newPage();
  await p.goto(url);
  const cdp=await p.context().newCDPSession(p);
  await cdp.send('Network.enable');
  await cdp.send('Network.setCacheDisabled',{cacheDisabled:true});
  await p.evaluate(async()=>{
    const {Prover}=await import('./prover.mjs');
    const mod=await WebAssembly.compileStreaming(fetch('./e2e.wasm'));
    const {source,vk}=await (await fetch('./manifest.json')).json();
    const ids=Uint8Array.from((source+vk).match(/../g),v=>parseInt(v,16));
    window.measureAsset=async path=>{
      const url=new URL(path,location);
      const start=performance.now();
      const bytes=new Uint8Array(await (await fetch(url)).arrayBuffer());
      const loaded=performance.now();
      if(path.includes('wkey')){
        window.prover=new Prover(mod);
        prover.put(0,bytes);
        prover.put(7,ids);
        if(!prover.api.load_wkey())throw Error('bad wkey');
      } else if(path.includes('zkey')) {
        const z=new Prover(mod);
        z.put(0,bytes);
        if(!z.api.load_zkey())throw Error('bad zkey');
      } else if(path.includes('circuit2.wasm')){
        await WebAssembly.compile(bytes);
      }
      const end=performance.now();
      await new Promise(r=>setTimeout(r,10));
      const entry=performance.getEntriesByName(url.href).at(-1);
      return {load:loaded-start,setup:end-loaded,ready:end-start,bytes:entry.encodedBodySize};
    };
  });
  async function trials(name,run) {
    const values=[];
    for(let i=0;i<6;i++) values.push(await run(i));
    out.trials[name]=values;
    out.medians[name]=Object.fromEntries(Object.keys(values[0]).map(k=>[k,median(values.slice(1).map(v=>v[k]))]));
    console.log(name,out.medians[name]);
    writeFileSync('measurements/assets.json',JSON.stringify(out,null,2)+'\n');
  }
  for(const file of Object.keys(sizes)){
    for(const encoding of ['raw','gzip','br']){
      await trials(file+'/'+encoding,async i=>{
        const v=await p.evaluate(path=>measureAsset(path),encoding+'/'+file+'?i='+i);
        assert.equal(v.bytes,sizes[file][encoding]);
        return v;
      });
    }
  }
  await trials('roots',()=>p.evaluate(()=>{
    const start=performance.now();
    const points=prover.api.check_roots();
    if(points!==126151) throw Error('root check '+points);
    return {points,ms:performance.now()-start};
  }));
  for(const rate of [50,10]){
    await cdp.send('Network.emulateNetworkConditions',{offline:false,latency:0,
      downloadThroughput:rate*1e6/8,uploadThroughput:-1});
    await trials(rate+'Mbps',i=>p.evaluate(path=>measureAsset(path),'saving.bin?i='+i));
  }
} finally {await browser.close();server.close();}
