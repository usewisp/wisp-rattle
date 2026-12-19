// End-to-end throughput and interoperability on the same synthetic data.
import {spawnSync,execFileSync} from 'node:child_process'
import {readFileSync} from 'node:fs'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
import {Prover} from '../groth16/wasm/prover.mjs'
import {engine} from '../scan/tools/runtime.mjs'
import {pool} from '../scan/tools/pool.mjs'

const run=(bin,args,options={})=>{
  const r=spawnSync(bin,args,{encoding:'utf8',...options})
  if(r.status!==0)throw Error(r.stderr||r.error||String(r.signal))
  return JSON.parse(r.stdout)
}
const node=(args,options)=>run(process.execPath,args,options)
const report={node:process.version}
function median(a){return [...a].sort((a,b)=>a-b)[Math.floor(a.length/2)]}
function measure(fn,n=5){
  fn()
  const runs=[]
  for(let i=0;i<n;i++){
    const t=performance.now()
    fn()
    runs.push(performance.now()-t)
  }
  return {median_ms:median(runs),samples_ms:runs}
}

const raw=execFileSync('target/after/cost',['fixture'])
let offset=0
const [z,w,r,s,expected,signals]=Array.from({length:6},()=>{
  const n=raw.readUInt32LE(offset)
  offset+=4
  const bytes=raw.subarray(offset,offset+n)
  offset+=n
  return bytes
})
const prefix={before:'target/before/',after:''}
const wasm=(stage,crate,name=crate)=>prefix[stage]+crate+'/wasm/target/wasm32-unknown-unknown/release/wisp_'+name+'_wasm.wasm'
report.proof={}
for(const stage of ['before','after']){
  const path=stage==='before'?prefix.before+'groth16/wasm/target/wasm32-unknown-unknown/release/wisp_wasm.wasm':'target/default.wasm'
  const prover=new Prover(await WebAssembly.compile(readFileSync(path)))
  const result=prover.prove(z,w,r,s)
  assert(expected.equals(result.proof)&&signals.equals(result.publicSignals))
  report.proof[stage]=measure(()=>prover.compute(r,s),9)
  if(stage==='after')prover.clear()
}
const k='10',n='5000'
const ref=node(['poseidon/tools/bench_reference.mjs',n,k])
report.poseidon={reference:ref}
for(const stage of ['before','after']){
  const native=run(prefix[stage]+'poseidon/target/release/bench',[n,k])
  const file=stage==='before'?wasm(stage,'poseidon'):'poseidon/wasm/target/scalar.wasm'
  const web=node(['poseidon/tools/bench_wasm.mjs',n,k],{env:{...process.env,WASM_FILE:resolve(file)}})
  for(const row of [native,web]){
    for(const column of ['chain_digest','root','verified','commitment','nullifier'])assert.equal(row[column],ref[column])
  }
  report.poseidon[stage]={native,wasm:web}
}

const {sig,bytes,sizes}=pool()
report.scan=[]
for(const {n,length,owned,v1} of sizes){
  const data=bytes.subarray(0,length)
  const input=Buffer.concat([sig,data])
  const row={n,length,hits:owned.length,v1}
  let oracle
  function check(result){
    const {hex,scan,hash}=result
    oracle??=hex
    assert(oracle===hex && hex.length===298*owned.length,'scanner output differs')
    return {scan_ms:scan,hash_ms:hash,median_scan_ms:median(scan.slice(1)),median_hash_ms:median(hash.slice(1))}
  }
  row.sdk=check(node(['tools/node.mjs','sdk'],{cwd:'scan',input}))
  for(const stage of ['before','after']){
    const native=check(run(prefix[stage]+'scan/target/release/bench',[],{input}))
    const module=await WebAssembly.compile(readFileSync(wasm(stage,'scan')))
    const core=engine(module,sig)
    const scan=[],hash=[]
    for(let i=0;i<4;i++){
      const start=performance.now()
      const count=core.scan(data)
      const split=performance.now()
      const out=core.finish()
      const end=performance.now()
      assert(count===owned.length&&Buffer.from(out).toString('hex')===oracle,'Wasm scan differs')
      scan.push(split-start)
      hash.push(end-split)
    }
    row[stage]={native,wasm:check({hex:oracle,scan,hash})}
    if(stage==='after'){
      if(n===10000){
        let slots
        row.padded=measure(()=>{slots=core.scanPadded(data)},3)
        const compact=[]
        for(let i=0;i<n;i++){
          assert.equal(slots[i*151+1],0)
          if(slots[i*151])compact.push(slots.subarray(i*151+2,(i+1)*151))
        }
        assert(Buffer.concat(compact).toString('hex')===oracle)
      }
      core.clear()
    }
  }
  for(const mode of ['workers','hybrid']){
    row[mode]=check(node(['tools/node.mjs',mode],{cwd:'scan',input}))
  }
  row.identical=true
  report.scan.push(row)
}
console.log(JSON.stringify(report))
