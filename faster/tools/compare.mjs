// Test-only injection in memory. Never use fixed blinders on private data.
import {registerHooks} from 'node:module';
import {execFileSync} from 'node:child_process';
import {mkdirSync,mkdtempSync,readFileSync,writeFileSync,rmSync} from 'node:fs';
import assert from 'node:assert/strict';

const [, , key, witness] = process.argv;
assert(key && witness, 'compare.mjs key.zkey test.wtns');
let patched=false;
registerHooks({
  load(url,ctx,next){
    const mod=next(url,ctx);
    if(!url.endsWith('/snarkjs/src/groth16_prove.js')) return mod;
    const source=Buffer.from(mod.source).toString()
      .replace('const r = curve.Fr.random();','const r = Fr.e(123456789);')
      .replace('const s = curve.Fr.random();','const s = Fr.neg(Fr.e(987654321));');
    assert(!source.includes('curve.Fr.random()') && source.includes('Fr.e(987654321)'));
    patched=true;
    return {...mod,source};
  }
});
const {groth16}=await import('snarkjs');
assert(patched);
// --save keeps a disposable oracle for the browser matrix.
const {proof,publicSignals}=await groth16.prove(key,witness,undefined,{singleThread:true});
if(process.argv.includes("--save")) writeFileSync("run/expected.json",JSON.stringify({proof:JSON.stringify(proof,null,1),publicSignals:JSON.stringify(publicSignals,null,1)}));
mkdirSync("target",{recursive:true});
const dir=mkdtempSync('target/compare-');
try {
  const paths={EXPECTED_PROOF:dir+'/proof.json',EXPECTED_PUBLIC:dir+'/public.json'};
  writeFileSync(paths.EXPECTED_PROOF,JSON.stringify(proof,null,1));
  writeFileSync(paths.EXPECTED_PUBLIC,JSON.stringify(publicSignals,null,1));
  execFileSync('cargo',['test','--test','differential','--','--ignored'],{
    stdio:'inherit',env:{...process.env,...paths,CIRCUIT_ZKEY:key,TEST_WTNS:witness}
  });
} finally {
  rmSync(dir,{recursive:true});
}

if(process.argv.includes('--wasm')){
  const {Prover}=await import('../wasm/prover.mjs');
  const {pool}=await import('./workers.mjs');
  const file='wasm/target/wasm32-unknown-unknown/release/wisp_wasm.wasm';
  const z=readFileSync(key),w=readFileSync(witness);
  const scalar=n=>Buffer.from(n.toString(16).padStart(64,'0'),'hex').reverse();
  const r=scalar(123456789n);
  const s=scalar(21888242871839275222246405745257275088548364400416034343698204186575808495617n-987654321n);
  const check=(actual,config)=>{
    assert(Buffer.from(actual.proof).equals(Buffer.from(JSON.stringify(proof,null,1))),config+' proof');
    assert(Buffer.from(actual.publicSignals).equals(Buffer.from(JSON.stringify(publicSignals,null,1))),config+' signals');
    console.log(JSON.stringify({config,identical:true}));
  };
  const module=await WebAssembly.compile(readFileSync(file));
  const p=new Prover(module);
  assert.throws(()=>p.prove(z.subarray(0,32),w,r,s),/invalid prover input/);
  assert.throws(()=>p.prove(z,w,r.subarray(0,31),s),/invalid prover input/);
  check(p.prove(z,w,r,s),'wasm 1');
  for(const n of [2,4,8]){
    const group=pool(module,z,w,n);
    try {
      await group.prepare();
      check(await group.compute(r,s),'wasm '+n);
    } finally {await group.close();}
  }
  if(process.argv.includes('--wide')){
    const wide=await WebAssembly.compile(readFileSync('target/wide.wasm'));
    check(new Prover(wide).prove(z,w,r,s),'wasm u128');
  }
}
