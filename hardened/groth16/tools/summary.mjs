import {readFileSync,writeFileSync} from 'node:fs';
import assert from 'node:assert/strict';

const rows=[];
function row(config,file,threads) {
  const run=JSON.parse(readFileSync('measurements/'+file+'.jsonl','utf8'));
  const median=run.prove_samples_ms.slice().sort((a,b)=>a-b)[2];
  assert.equal(run.threads,threads);
  assert.equal(run.warmups,1);
  assert.equal(run.prove_samples_ms.length,5);
  assert(Math.abs(median-run.prove_ms)<0.001 && run.peak_rss_kib>0);
  rows.push({config, prove_ms:+median.toFixed(3), peak_rss_mib:+(run.peak_rss_kib/1024).toFixed(3)});
}
for(const n of [1,2,4,8]) row('snarkjs '+n+(n===1?' worker':' workers'),'ref-'+n,n);
row('snarkjs singleThread','ref-single',1);
for(const n of [1,2,4,8]) row('native '+n+(n===1?' thread':' threads'),'native-'+n,n);
for(const n of [1,2,4,8]) row('wasm '+n+(n===1?' thread':' workers'),'wasm-'+n,n);
row('wasm 1 thread u128','wasm-wide',1);
writeFileSync('measurements/summary.json',JSON.stringify(rows,null,2)+'\n');
