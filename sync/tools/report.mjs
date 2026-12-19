import {readFileSync,writeFileSync,existsSync} from 'node:fs'
import {gzipSync} from 'node:zlib'
import assert from 'node:assert/strict'
import {totals} from './mock.mjs'

const runs=readFileSync('measurements/raw.jsonl','utf8').trim().split('\n').map(x=>JSON.parse(x))
const summary=[],groups=new Map(),proofs=new Map(),logs={}
for(const x of runs){
  const mode=x.profile?'paced':'virtual'
  const id=[x.host,x.kind,x.n,x.rep,mode].join('-')
  const key=[x.host,x.kind,x.n,mode].join('-')
  const file='target/'+id+'.json'
  if(existsSync(file)){
    const log=JSON.parse(readFileSync(file))
    for(const [name,value] of Object.entries(totals(log)))assert.equal(value,x[name])
    assert.equal(x.balanceBytes,totals(log.slice(0,x.atBalance)).bytes)
    let pos=x.base
    for(const req of log.filter(e=>e.from!==undefined)){
      assert.equal(req.from,pos)
      pos=req.to
    }
    assert.equal(pos,x.n)
    const sample=x.kind+'-'+x.n
    if(logs[sample]) assert.deepEqual(logs[sample],log)
    else logs[sample]=log
  }
  if(!groups.has(key))groups.set(key,[])
  groups.get(key).push(x)
  const evidence=[x.root,x.notes,x.balances]
  if(proofs.has(x.n))assert.deepEqual(proofs.get(x.n),evidence)
  proofs.set(x.n,evidence)
}
assert.equal(runs.length,160)
assert.equal(groups.size,32)
if(Object.keys(logs).length===12)writeFileSync('measurements/requests.json.gz',gzipSync(JSON.stringify(logs)))
for(const [key,rows] of groups){
  assert.deepEqual(rows.map(x=>x.rep).sort(),[1,2,3,4,5],key)
  const median=f=>rows.map(f).sort((a,b)=>a-b)[2]
  const x=rows[0]
  const {host,kind,n,base,profile,requests,bytes,identifying,indices,proofs,rpc,nullifiers,ranges}=x
  const record={host,kind,n,base,mode:profile?'paced':'virtual',requests,bytes,identifying,indices,proofs,rpc,nullifiers,ranges,
    peakMiB:median(r=>r.peakKiB)/1024,
    balanceMs:median(r=>r.balanceTime),spendMs:median(r=>r.spendTime)}
  if(!profile){
    for(const [ms,mbps] of [[50,50],[150,10]]){
      record['model'+ms]={
        balanceMs:median(r=>r.balanceTime+ms*r.atBalance+.008*r.balanceBytes/mbps),
        spendMs:median(r=>r.spendTime+ms*r.requests+.008*r.bytes/mbps)
      }
    }
  }
  summary.push(record)
}
summary.sort((a,b)=>a.mode.localeCompare(b.mode)||a.n-b.n||b.host.localeCompare(a.host)||a.kind.localeCompare(b.kind))
writeFileSync('measurements/summary.json',JSON.stringify(summary,null,2)+'\n')
const cols=(...cells)=>'| '+cells.join(' | ')+' |\n'
const size=x=>(x.base||x.n).toLocaleString('en-US')+(x.base?' + 1,000':'')
const pair=x=>(x.balanceMs/1000).toFixed(3)+' / '+(x.spendMs/1000).toFixed(3)
const all=summary.filter(x=>x.mode==='virtual')
let md='### Measured local times and modeled links\n\nEach pair gives seconds to balance / ready to spend. Peak is MiB. The last two pairs include modeled round trips and transfer.\n\n'
md+=cols('Pool','Host','Path','Local s','Peak','50 ms, 50 Mbit/s','150 ms, 10 Mbit/s')+cols('---','---','---','---:','---:','---:','---:')
for(const x of all)md+=cols(size(x),x.host,x.kind,pair(x),x.peakMiB.toFixed(1),pair(x.model50),pair(x.model150))
md+='\n### Traffic and disclosure\n\nCounts include the proof step. Both hosts sent the same requests. ID counts ciphertext and commitment lookups together. N counts nullifiers tested, including repeats. Each N discloses two addresses to the RPC.\n\n'
md+=cols('Pool','Path','Requests','Bytes','Ranges','ID','By ciphertext','By commitment','RPC','N')+cols('---','---','---:','---:','---:','---:','---:','---:','---:','---:')
for(const x of all.filter(x=>x.host==='node'))md+=cols(size(x),x.kind,x.requests,x.bytes,x.ranges,x.identifying,x.indices,x.proofs,x.rpc,x.nullifiers)
md+='\n### Timer-paced check at 50 ms and 50 Mbit/s\n\nThese separate runs actually awaited the modeled delay on every request.\n\n'
md+=cols('Pool','Host','Path','Balance / spend s','Peak MiB')+cols('---','---','---','---:','---:')
for(const x of summary.filter(x=>x.mode==='paced'))md+=cols(size(x),x.host,x.kind,pair(x),x.peakMiB.toFixed(1))
console.log(md)
const doc=readFileSync('README.md','utf8')
writeFileSync('README.md',doc.replace(/<!-- tables -->[\s\S]*<!-- end tables -->/,'<!-- tables -->\n'+md+'\n<!-- end tables -->'))
