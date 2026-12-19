import {readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createHash} from 'node:crypto';
import assert from 'node:assert/strict';
import {Prover} from '../../groth16/wasm/prover.mjs';
import {calculator} from '../browser/witness.mjs';
import {deposit} from '../tools/deposit.mjs';

const {zKey,groth16,wtns}=createRequire(import.meta.url)('snarkjs');
const data=path=>new Uint8Array(readFileSync(path));
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const z=data('../../ref/circuit2.zkey');
const w=data('target/circuit2.wkey');
const circuit=data('../../ref/circuit2.wasm');
const release='wasm/target/wasm32-unknown-unknown/release/';
const module=await WebAssembly.compile(data(release+'e2e_wasm.wasm'));
const poseidon=await WebAssembly.compile(data('../poseidon/'+release+'wisp_poseidon_wasm.wasm'));
const calculate=calculator(await WebAssembly.compile(circuit));
const input=deposit(poseidon);
try {
  const vk=await zKey.exportVerificationKey(z);
  const ids=JSON.parse(readFileSync('browser/manifest.json','utf8'));
  assert.deepEqual(ids,{source:sha(z),vk:sha(JSON.stringify(vk)),circuit:sha(circuit),wkey:sha(w)});
  const keyIds=Buffer.from(ids.source+ids.vk,'hex');
  const p=new Prover(module);
  p.put(0,w);
  for(const i of [0,32]){
    const bad=Buffer.from(keyIds);
    bad[i]^=1;
    p.put(7,bad);
    assert.equal(p.api.load_wkey(),0);
  }
  p.put(7,keyIds);
  assert.equal(p.api.load_wkey(),1);
  const other=deposit(poseidon);
  const mixed={...other,root:BigInt(other.root),outAmount:other.outAmount.map(BigInt)};
  for(const x of [other,mixed,input]){
    const file={type:'mem'};
    await wtns.calculate(x,circuit,file);
    assert.deepEqual(calculate(x),file.data);
  }
  const witness=calculate(input);
  assert.throws(()=>calculate({...input,inAmount:[0]}));
  assert.throws(()=>calculate({...input,root:Number.MAX_VALUE}));
  assert.throws(()=>calculate({...input,outputCommitment:['0','0']}));
  const r=new Uint8Array(32),s=new Uint8Array(32);
  new DataView(r.buffer).setUint32(0,123456789,true);
  new DataView(s.buffer).setUint32(0,987654321,true);
  const a=new Prover(module).prove(z,witness,r,s);
  p.put(1,witness);
  assert.equal(p.api.set_witness(),1);
  const b=p.compute(r,s);
  assert.deepEqual(a,b);
  const json=v=>JSON.parse(new TextDecoder().decode(v));
  for(const result of [a,b]){
    assert.equal(await groth16.verify(vk,json(result.publicSignals),json(result.proof)),true);
  }
  console.log(JSON.stringify({identical:true,proofBytes:a.proof.length,signalBytes:a.publicSignals.length,verified:2,witnessComparisons:3}));
} finally {await globalThis.curve_bn128?.terminate();}
