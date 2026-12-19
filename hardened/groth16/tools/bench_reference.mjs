import os from 'node:os';
import {readFileSync} from 'node:fs';
import {groth16} from 'snarkjs';
import assert from 'node:assert/strict';

const [,,key,path,mode]=process.argv;
assert(key && path && ['default','single','1','2','4','8'].includes(mode),
  'bench_reference.mjs circuit2.zkey test.wtns default|single|1|2|4|8');
if (Number(mode)) {
  const cpus=os.cpus().slice(0,Number(mode));
  os.cpus=()=>cpus;
}
const z=new Uint8Array(readFileSync(key));
const w=new Uint8Array(readFileSync(path));
const options=mode==='single' ? {singleThread:true} : undefined;
const median=xs=>[...xs].sort((a,b)=>a-b)[2];
const parse=[], prove=[], total=[];
try {
  for(let i=0;i<6;i++){
    // snarkjs parses headers up front and reads the five query sections lazily.
    // Use its built-in logger to bracket those reads without editing the package.
    let parsed=0, sections=0, reading;
    const logger={
      debug(msg){
        if(msg==='Building ABC' || (reading!==undefined && msg.startsWith('Multiexp start:'))){
          parsed+=performance.now()-reading;
          reading=undefined;
          sections++;
        } else if(/^Reading (A|B1|B2|C|H) Points$/.test(msg)) reading=performance.now();
      },
      error:console.error
    };
    const start=performance.now();
    reading=start;
    await groth16.prove(z,w,logger,options);
    const ms=performance.now()-start;
    assert.equal(sections,6);
    if(i>0){
      total.push(ms);
      parse.push(parsed);
      prove.push(ms-parsed);
    }
  }
  if (Number(mode)) assert.equal(globalThis.curve_bn128.tm.workers.length,Number(mode));
  console.log(JSON.stringify({
    impl:'snarkjs',mode,node:process.version,threads:globalThis.curve_bn128?.tm.concurrency ?? 1,
    warmups:1,runs:5,parse_ms:median(parse),prove_ms:median(prove),total_ms:median(total),
    peak_rss_kib:process.resourceUsage().maxRSS,parse_samples_ms:parse,prove_samples_ms:prove
  }));
} finally {
  await globalThis.curve_bn128?.terminate();
}
