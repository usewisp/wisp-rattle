import {pool} from './pool.mjs'
import {browserRun} from './browser.mjs'
import {spawnSync} from 'node:child_process'
import {writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'
import {cpus,release} from 'node:os'
const {sig,bytes,sizes}=pool()
const report={node:process.version,cpu:cpus()[0].model,os:release(),runs:[]}
function run(command,args,input){
 const r=spawnSync(command,args,{input,encoding:'utf8'})
 if(r.status!==0)throw Error(r.stderr||String(r.error||r.signal))
 return JSON.parse(r.stdout)
}
const quick=process.argv.includes('--quick')
for(const {n,owned,length,v1} of sizes){
 if(n>10000&&quick)break
 const input=Buffer.concat([sig,bytes.subarray(0,length)])
 let oracle
 for(const host of ['node','native','chromium']){
  for(const mode of host==='native'?['rust']:['sdk','wasm','workers','hybrid']){
   const {hex,...r}=host==='native'?run('target/release/bench',[],input):
    host==='node'?run(process.execPath,['tools/node.mjs',mode],input):await browserRun(mode,input)
   oracle??=hex
   if(hex!==oracle)throw Error(host+' '+mode+' disagrees at hex digit '+[...oracle].findIndex((x,i)=>x!==hex[i]))
   const out=Buffer.from(hex,'hex')
   assert.equal(out.length,149*owned.length)
   assert.deepEqual(owned.map((_,i)=>out.readUInt32LE(i*149)),owned)
   const record={n,v1,length,owned:owned.length,host,mode,...r}
   console.log(record)
   report.runs.push(record)

  }
 }
}
if(!quick)writeFileSync('measurements/raw.json',JSON.stringify(report,null,2)+'\n')
