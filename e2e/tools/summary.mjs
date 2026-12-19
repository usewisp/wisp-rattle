import {readFileSync,writeFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import {rows,median} from './stats.mjs';

const read = file => JSON.parse(readFileSync('measurements/'+file+'.json'));
const baseline=read('baseline'), trial=read('serial-setup'), final=read('final'), assets=read('assets');
for(const run of [baseline,trial,final]){
  assert.equal(run.samples.length,48);
  assert(run.samples.every(x=>x.verified));
}
assert.deepEqual(final.sizes,assets.sizes);
const stages=rows(final);
for(const encoding of ['raw','gzip','br']){
  for(const step of ['load','setup','ready']) {
    const value = ext=>assets.medians['circuit2.'+ext+'/'+encoding][step];
    stages.push({stage:'key_'+step,config:'asset-'+encoding,today_ms:value('zkey'),new_ms:value('wkey')});
    stages.push({stage:'circuit_'+step,config:'asset-'+encoding,today_ms:value('wasm'),new_ms:value('wasm')});
  }
}
const workers={};
for(const mode of ['4','default']){
  workers[mode]=['today','new'].map(side=>{
    const counts=new Set(final.samples.filter(s=>s.config.startsWith(mode+'-')&&s.side===side).map(s=>s.workers));
    assert.equal(counts.size,1);
    return [...counts][0];
  });
}
const summary={stages,sizes:final.sizes,chromium:final.chromium,body_encoding:'gzip',
  workers,samples_per_median:5,
  point_compression:{...assets.medians.roots,transfer_10_ms:assets.medians['10Mbps'].load,
    transfer_50_ms:assets.medians['50Mbps'].load,bytes:assets.medians['10Mbps'].bytes}};
writeFileSync('measurements/summary.json',JSON.stringify(summary,null,2)+'\n');

function table(run){
  const data=rows(run);
  const names=new Set(data.map(x=>x.stage));
  for(const name of names){
    const cells=data.filter(x=>x.stage===name).map(x=>x.today_ms.toFixed(1)+' / '+x.new_ms.toFixed(1));
    console.log('| '+name+' | '+cells.join(' | ')+' |');
  }
}
for(const run of [baseline,trial,final]) {table(run); console.log();}
for(const config of ['4-cold','4-warm','default-cold','default-warm']){
  for(const side of ['today','new']){
    const samples=final.samples.filter(s=>s.config===config&&s.side===side&&s.i);
    const trace={};
    for(const k of Object.keys(samples[0].trace)){
      if(typeof samples[0].trace[k]==='number') trace[k]=median(samples.map(s=>s.trace[k]));
    }
    console.log(config,side,JSON.stringify(trace),JSON.stringify(samples[0].trace.transfers));
  }
}
