import {readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {zKey,groth16} from 'snarkjs';
import assert from 'node:assert/strict';

const [,,key,dir]=process.argv;
assert(key && dir,'verify.mjs circuit2.zkey output_directory');
const read=file=>JSON.parse(readFileSync(join(dir,file),'utf8'));
try {
  const vk=await zKey.exportVerificationKey(key);
  const ok=await groth16.verify(vk,read('public.json'),read('proof.json'));
  assert(ok,'snarkjs rejected proof');
  writeFileSync(join(dir,'verification_key.json'),JSON.stringify(vk,null,1));
  console.log(JSON.stringify({verified:ok,publicSignals:vk.nPublic}));
} finally {
  await globalThis.curve_bn128?.terminate();
}
