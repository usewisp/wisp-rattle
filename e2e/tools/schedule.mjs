// Paired diagnostic for cross-run variability in warm proving time.
import {writeFileSync} from 'node:fs';
import {launch} from '../../race/tools/browser.mjs';
import {serve} from './serve.mjs';
import {median} from './stats.mjs';

const {server,url}=await serve(true,false);
const browser=await launch();
const results=[];
try {
  for(const count of [4,8]){
    const page=await browser.newPage();
    await page.addInitScript(()=>Object.defineProperty(navigator,'hardwareConcurrency',{value:4}));
    await page.goto(url);
    const samples=await page.evaluate(async count=>{
      const {pool,createPool}=await import('./pool.mjs');
      const {deposit}=await import('./deposit.mjs');
      const bytes=async name=>new Uint8Array(await (await fetch(name)).arrayBuffer());
      const compile=name=>WebAssembly.compileStreaming(fetch(name));
      const w={type:'mem'};
      await snarkjs.wtns.calculate(deposit(await compile('poseidon.wasm')),await bytes('circuit2.wasm'),w);
      const z=await bytes('circuit2.zkey');
      const vk=await snarkjs.zKey.exportVerificationKey(z);
      const old=await pool(await compile('prover.wasm'),z,count);
      const next=createPool(count);
      const {source,vk:vkHash}=await (await fetch('manifest.json')).json();
      const ids=Uint8Array.from((source+vkHash).match(/../g),v=>parseInt(v,16));
      await next.load(await compile('e2e.wasm'),await bytes('circuit2.wkey'),ids);
      const samples=[];
      for(let i=0;i<6;i++){
        const record={};
        for(const name of i%2?['strided','queued']:['queued','strided']){
          const t={};
          const start=performance.now();
          const {proof,publicSignals}=name==='strided'?await old(t,w.data):await next.prove(w.data,t);
          const elapsed=performance.now()-start;
          const verified=await snarkjs.groth16.verify(vk,publicSignals,proof);
          if(!verified) throw Error('Failed scheduler verification');
          record[name]={prove:elapsed-(t.parse??t.witnessParse),elapsed,verified};
        }
        samples.push(record);
      }
      next.close();
      return samples;
    },count);
    const times={};
    for(const name of ['strided','queued']){
      times[name]=median(samples.slice(1).map(s=>s[name].prove));
    }
    results.push({count,times,samples});
    console.log(count,times);
    await page.close();
  }
  writeFileSync('measurements/schedule.json',JSON.stringify(results,null,2)+'\n');
} finally {await browser.close();server.close();}
