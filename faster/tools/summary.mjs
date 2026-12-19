import {readFileSync as read,writeFileSync as write,existsSync} from 'node:fs';
const folder='measurements/';
const json=file=>JSON.parse(read(folder+file));
const profile=json('profile.json');
const hits={mont:0,point:0,buckets:0,alloc:0,other:0};
for (const [s,n] of profile.hits){
 const label=s.includes('field4mont')?'mont':/malloc|alloc/.test(s)?'alloc':/batch|signed|window_sum|3Msm.*3new/.test(s)?'buckets':/queue|apply|Jacobian|2g2|inverse/.test(s)?'point':'other';
 hits[label]+=n;
}
const total=Object.values(hits).reduce((a,b)=>a+b);
console.log('MSM samples',hits,total);
const median=a=>a.sort((x,y)=>x-y)[Math.floor(a.length/2)];
const stages=p=>Object.fromEntries(Object.keys(p.stages[0]).map(k=>[k,median(p.stages.map(s=>s[k][0]))]));
console.log('stages',stages(profile));
const result=[];
const round=x=>Math.round(x*1000)/1000;
for (const side of ['snarkjs','previous','default','small','small-glv','default-sab','shift','shift-sab','split','native']){
 for(const n of [1,2,4,8]){
  if(side==='split'&&n<4)continue;
  const native=side==='native';
  const file=side+'-'+n+(native?'.jsonl':'.json');
  if(!existsSync(folder+file))throw Error('Missing '+file);
  const data=json(file);
  const table=side==='snarkjs'?null:side.startsWith('shift')?n*4:0;
  const row={config:(native?'native':'Chromium '+side)+' '+n,
   prove_ms:round(data.prove_ms),peak_mib:round(native?data.peak_rss_kib/1024:data.peak_mib),table_mib:table};
  result.push(row);
  console.log(row.config,row.prove_ms,row.peak_mib,table,data.linear_mib?.reduce((a,b)=>a+b));
 }
}
write(folder+'summary.json',JSON.stringify(result,null,2)+'\n');
