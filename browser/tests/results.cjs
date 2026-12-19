// Recheck saved timings, artifact identity and absence of host code imports.
const assert = require('node:assert/strict')
const {readFileSync} = require('node:fs')
const {createHash} = require('node:crypto')
const {hash,prover,modules,native} = require('../out/results.json')
for (const [name,meta] of Object.entries(modules)) {
  const data = readFileSync('out/'+name)
  assert.equal(data.length,meta.bytes)
  assert.equal(createHash('sha256').update(data).digest('hex'),meta.sha256)
  if (name.endsWith('.wasm')) {
    const mod = new WebAssembly.Module(data)
    assert.deepEqual(WebAssembly.Module.imports(mod),[])
  }
}
for (const result of [hash,prover,native]) {
  for (const [label,a] of Object.entries(result.samples)) {
    assert.equal(a.length,5)
    assert(a.every(v=>Number.isFinite(v) && v>0))
    assert.equal(result.median[label],a.toSorted((a,b)=>a-b)[2])
  }
}
assert.equal(hash.n,1024)
assert.equal(prover.verified,true)
let x=7n
for(let i=0;i<1000;i++) x=x*x%21888242871839275222246405745257275088548364400416034343698204186575808495617n
assert.deepEqual(prover.signals,[String(x)])
console.error('Artifact hashes, import tables, medians and final square passed.')
const previous = require('../out/previous-results.json')
assert.deepEqual(prover.proof, previous.prover.proof)
assert.deepEqual(prover.signals, previous.prover.signals)
assert.equal(hash.first, previous.hash.first)
assert.equal(hash.last, previous.hash.last)
console.error('Prior proof, public signal and first and last note hashes match.')
