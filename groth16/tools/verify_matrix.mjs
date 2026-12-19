import {readFileSync} from 'node:fs';
import os from 'node:os';
import assert from 'node:assert/strict';
import {zKey,groth16} from 'snarkjs';

const cpus=os.cpus().slice(0,2);
os.cpus=()=>cpus;
const [,,key,...dirs]=process.argv;
assert(key && dirs.length,'verify_matrix.mjs key.zkey output_directory ...');
const proofs=new Set();
try {
  const vk=await zKey.exportVerificationKey(key);
  for(const dir of dirs) {
    const bytes=readFileSync(dir+'/proof.json','utf8');
    assert(!proofs.has(bytes),dir+' repeated proof');
    proofs.add(bytes);
    const signals=JSON.parse(readFileSync(dir+'/public.json','utf8'));
    assert(await groth16.verify(vk,signals,JSON.parse(bytes)),dir+' rejected');
    console.log(JSON.stringify({dir,verified:true,signals:signals.length}));
  }
} finally {await globalThis.curve_bn128?.terminate();}
