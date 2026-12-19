// Test-only injection in memory. Never use fixed blinders on private data.
import {registerHooks} from 'node:module';
import {execFileSync} from 'node:child_process';
import {mkdirSync,mkdtempSync,writeFileSync,rmSync} from 'node:fs';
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
const {proof,publicSignals}=await groth16.prove(key,witness,undefined,{singleThread:true});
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
