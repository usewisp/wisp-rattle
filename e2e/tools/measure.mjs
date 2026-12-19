import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {launch} from '../../race/tools/browser.mjs';
import {serve} from './serve.mjs';
const final=process.argv.includes('--final');
const prefix=final?'final':'baseline';
const {server,url,sizes}=await serve(final);
const browser=await launch();
const samples=[];
try {
  async function page(forced) {
    const p=await browser.newPage();
    if(forced) await p.addInitScript(n=>Object.defineProperty(navigator,'hardwareConcurrency',{value:n}),forced);
    p.on('pageerror',e=>console.error(e));
    await p.goto(url);
    return p;
  }
  const verifier=await page(4);
  const input=await verifier.evaluate(async()=>{
    window.vk=await snarkjs.zKey.exportVerificationKey('./circuit2.zkey');
    return (await import('./deposit.mjs')).deposit(await WebAssembly.compileStreaming(fetch('./poseidon.wasm')));
  });
  let digest,signals;
  for(const forced of [4,null]) {
    for(const state of ['cold','warm']) {
      const pages={};
      for(let i=0;i<=5;i++) {
        for(const side of ['today','new']) {
          const p=pages[side]??=await page(forced);
          const result=await p.evaluate(async opts=>(await import('./harness.mjs')).sample(opts),{side,input,final});
          const {times,trace,hc}=result;
          if(forced) assert.equal(hc,forced);
          const workers=side==='today'?result.workers:p.workers().filter(w=>w.url().endsWith('pool.mjs')).length;
          assert.equal(workers,Math.min(hc,side==='today'?64:8));
          assert.deepEqual(result.digest,digest??=result.digest);
          assert.deepEqual(result.publicSignals,signals??=result.publicSignals);
          const verified=await verifier.evaluate(({proof,publicSignals})=>snarkjs.groth16.verify(vk,publicSignals,proof),result);
          assert.equal(verified,true);
          const sample={config:(forced?'4':'default')+'-'+state,side,i,hc,workers,verified,times,trace};
          console.log(JSON.stringify({...sample,trace:undefined}));
          samples.push(sample);
          writeFileSync('measurements/'+prefix+'.json',JSON.stringify({chromium:browser.version(),sizes,samples},null,2)+'\n');
          if(state==='cold'||i===5){await p.close();delete pages[side];}
        }
      }
    }
  }
} finally {await browser.close();server.close();}
