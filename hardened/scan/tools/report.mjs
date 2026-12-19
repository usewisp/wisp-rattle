import assert from 'node:assert/strict'
import {readFileSync, writeFileSync} from 'node:fs'
const {runs}=JSON.parse(readFileSync('measurements/raw.json'))
assert.equal(runs.length,18)
function median(values) {
  assert.equal(values.length,4)
  assert(values.every(x=>x>0))
  return values.slice(1).sort((a,b)=>a-b)[1]
}
const round=x=>Number(x.toFixed(3))
function metrics(row) {
  const ms=median(row.scan)
  return [Math.round(row.n*1000/ms),round(ms),round(median(row.hash)),round(row.peakKiB/1024)]
}
const summary=[]
const names=['Scan throughput','Find owned notes','Commitments and nullifiers','Peak resident memory']
const units=['outputs/s','ms','ms','MiB']
const label={node:'Node',chromium:'Chromium',native:'Linux',rust:'native Rust',sdk:'SDK + codec',wasm:'WASM',workers:'4 workers',hybrid:'WebCrypto hybrid'}
for(const n of [10000,100000]) {
  const rows=runs.filter(r=>r.n===n)
  assert.equal(new Set(rows.map(r=>r.host+r.mode)).size,9)
  console.log('### '+n.toLocaleString('en-US')+' outputs\n')
  console.log('| Host | Implementation | Outputs/s | Scan ms | Hash ms | Peak MiB |')
  console.log('|---|---|---:|---:|---:|---:|')
  for(const row of rows) {
    assert.equal(row.owned,n===10000?12:48)
    const values=metrics(row)
    console.log('| '+[label[row.host],label[row.mode],values[0].toLocaleString('en-US'),...values.slice(1).map(x=>x.toFixed(3))].join(' | ')+' |')
    if(row.mode==='sdk')continue
    for(const host of row.host==='native'?['node','chromium']:[row.host]) {
      const base=metrics(rows.find(x=>x.host===host&&x.mode==='sdk'))
      const config=n+' outputs, '+label[host]+' SDK + codec vs '+label[row.host]+' '+label[row.mode]
      names.forEach((item,i)=>summary.push({item,config,today:base[i],new:values[i],unit:units[i]}))
    }
  }
  console.log()
}
assert.equal(summary.length,64)
writeFileSync('measurements/summary.json',JSON.stringify(summary,null,2)+'\n')
