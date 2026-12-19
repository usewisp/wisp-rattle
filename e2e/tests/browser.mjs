import assert from 'node:assert/strict';
import {launch} from '../../race/tools/browser.mjs';
import {serve} from '../tools/serve.mjs';

const {server,url}=await serve(true,false);
const browser=await launch();
try {
  const p=await browser.newPage();
  await p.addInitScript(()=>Object.defineProperty(navigator,'hardwareConcurrency',{value:4}));
  const requests=[];
  p.on('request',r=>requests.push(new URL(r.url()).pathname));
  await p.goto(url);
  const checks=await p.evaluate(async()=>{
    const {prove}=await import('./prove.mjs');
    const {deposit}=await import('./deposit.mjs');
    const {decode}=await import('./harness.mjs');
    const poseidon=await WebAssembly.compileStreaming(fetch('./poseidon.wasm'));
    const vk=await snarkjs.zKey.exportVerificationKey('./circuit2.zkey');
    const first=deposit(poseidon),second=deposit(poseidon);
    async function verify(result) {
      const {proof,publicSignals}=decode(result);
      if(!await snarkjs.groth16.verify(vk,publicSignals,proof)) throw Error('Invalid proof');
      return publicSignals;
    }
    const one=prove(first);
    const busy=await prove(first).then(()=>false,e=>e.message.includes('progress'));
    const a=await one;
    const b=await prove({...second, root:BigInt(second.root)});
    const c=await prove(first);
    const x=await verify(a),y=await verify(b),z=await verify(c);
    return {busy,changed:JSON.stringify(x)!==JSON.stringify(y),matched:JSON.stringify(x)===JSON.stringify(z),
      fresh:JSON.stringify(a.proofBytes)!==JSON.stringify(c.proofBytes)};
  });
  assert.deepEqual(checks,{busy:true,changed:true,matched:true,fresh:true});
  for(const f of ['circuit2.wasm','circuit2.wkey','e2e.wasm']){
    assert.equal(requests.filter(path=>path==='/'+f).length,1);
  }
  await p.reload();
  await p.route('**/circuit2.wkey',route=>route.fulfill({body:Buffer.alloc(100)}));
  const bad=await p.evaluate(async()=>{
    const {prove}=await import('./prove.mjs');
    return prove({}).then(()=>false,e=>e.message.includes('Mismatched'));
  });
  assert.equal(bad,true);
  console.log(JSON.stringify({...checks,verified:3,rejectedBadFile:bad}));
} finally {await browser.close();server.close();}
