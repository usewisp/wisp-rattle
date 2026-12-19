const assert=require('node:assert/strict')
const fs=require('node:fs')
const {createHash}=require('node:crypto')
const load=name=>JSON.parse(fs.readFileSync('out/'+name+'.json'))
const hash=b=>createHash('sha256').update(b).digest('hex')
const report=load('race3')
const fuzz=load('fuzz')
assert.deepEqual(report.fixture.header,[33862,7,65536])
assert.equal(report.fixture.coefficients,67728)
assert.equal(fuzz.elf,report.modules.staged.sha256)
assert.equal(fuzz.wasm.vectors,report.modules['staged.wasm'].sha256)
assert(fuzz.operations>=100000 && fuzz.matched)
for(const [name,digest] of Object.entries(fuzz.wasm)) assert.equal(hash(fs.readFileSync('out/'+name+'.wasm')),digest)
for(const [name,meta] of Object.entries(report.modules)){
  const bytes=fs.readFileSync('out/'+name)
  assert.equal(bytes.length,meta.length)
  assert.equal(hash(bytes),meta.sha256)
  if(name.endsWith('.wasm')) assert.deepEqual(WebAssembly.Module.imports(new WebAssembly.Module(bytes)),[])
}
require('../race3/artifacts.js')
for(const [k,name] of Object.entries({rust:'rust-groth16.wasm',rattle:'staged.wasm',data:'staged.data'})){
  assert.equal(hash(Buffer.from(assets[k],'base64')),report.modules[name].sha256)
}
let x=7n
const signals=[]
for(let i=1;i<=33860;i++){
  x=x*x%21888242871839275222246405745257275088548364400416034343698204186575808495617n
  if(i>33853) signals.push(String(x))
}
let checked=0
function inspect(run,lanes) {
  assert.deepEqual(Object.keys(run.results).sort(),lanes.sort())
  assert.equal(run.count,run.limit==='default'?Math.min(8,run.hardware):run.limit)
  assert.equal(run.snarkWorkers,run.limit==='default'?Math.min(64,run.hardware):run.limit)
  assert.equal(run.signals,JSON.stringify(signals,null,1))
  assert.equal(run.proof,report.runs[0].proof)
  for(const [name,row] of Object.entries(run.results)) {
    assert.equal(row.samples.length,5)
    assert.equal(row.median,row.samples.map(s=>s.ms).toSorted((a,b)=>a-b)[2])
    for(const s of [row.warmup,...row.samples]) {
      assert(s.verified && s.matched && s.ms>0)
      if(name!=='snarkjs'){
        assert.deepEqual(Object.keys(s.stages),['parse','cosets','H','windows','finish'])
        assert(s.stages.windows>0 && s.stages.cosets>0)
      }
      checked++
    }
  }
}
assert.deepEqual(report.runs.map(r=>r.limit),[4,'default',1,2,8])
for(const run of report.runs) inspect(run,['rust','rattle','snarkjs'])
if(process.argv.includes('--experiments')){
  inspect(load('variants'),['rust','baseline','flags','stack','calls','product'])
  inspect(load('vectors'),['rust','calls','vectors'])
}
console.error(checked,'proof records passed. Modules, fuzz digests, medians and seven signals agree.')
