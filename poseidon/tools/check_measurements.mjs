import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'

const path = name => new URL('../measurements/'+name+'.json',import.meta.url)
const load = name => JSON.parse(readFileSync(path(name)))
const write = process.argv.includes('--write')
function record(name, value) {
  if (write) writeFileSync(path(name),JSON.stringify(value,null,2)+'\n')
  assert.deepEqual(load(name),value)
}
function median(values) {
  assert.equal(values.length,5)
  for (const x of values) assert(Number.isSafeInteger(x) && x > 0)
  return [...values].sort((a,b)=>a-b)[2]
}

const baseline = load('baseline')
const expected = load('runs/reference-1')
const times = ['ns_per_hash','raw_ns_per_hash','build_ns','verify_ns','note_ns']
function collect(name) {
  const runs = Array.from({length:5},(_,i) => load('runs/'+name+'-'+(i+1)))
  for (const r of runs) {
    assert.equal(r.n,baseline.n)
    assert.equal(r.chain_digest,baseline.chain_digest)
    assert.equal(r.depth,26)
    assert.equal(r.k,12)
    assert.equal(r.leaves,2**r.k)
    assert.equal(r.verified,true)
    for (const field of ['root','commitment','nullifier']) {
      assert.match(r[field],/^\d+$/)
      assert.equal(r[field],expected[field])
    }
  }
  const result = {...runs[0],runs:5}
  for (const key of times) {
    if (key === 'raw_ns_per_hash' && name === 'reference') {
      for (const r of runs) assert.equal(r[key],null)
      result.bn_ns_per_hash = median(runs.map(r=>r.bn_ns_per_hash))
    } else result[key] = median(runs.map(r=>r[key]))
  }
  if (name === 'scalar' || name === 'simd') {
    result.variant = name
    result.internal_decimal_ns_per_hash = median(runs.map(r=>r.internal_decimal_ns_per_hash))
  }
  record(name,result)
  return result
}

const reference = collect('reference')
const native = collect('native')
const scalar = collect('scalar')
const simd = collect('simd')
const wasm = scalar
record('wasm',wasm)
const labels = ['Chained hash (decimal)','Chained hash (raw Fr, reference BN proxy)',
  'Tree build (4096 leaves, depth 26)','One path verification','Note commitment + nullifier']
const summary = times.map((key,i) => {
  const ms = key === 'build_ns'
  const divisor = ms ? 1e6 : 1e3
  const ref = key === 'raw_ns_per_hash' ? reference.bn_ns_per_hash : reference[key]
  return {item:labels[i],unit:ms?'ms':'µs',reference:ref/divisor,
    ours_native:native[key]/divisor,ours_wasm:wasm[key]/divisor}
})
record('summary',summary)
console.log('Matched baseline chain, tree parameters, roots, proofs, notes and medians for 20 runs')
console.table([reference,native,scalar,simd].map(r=>({name:r.variant ?? r.impl,
  ...Object.fromEntries(times.map(t=>[t,r[t]])),bn_ns_per_hash:r.bn_ns_per_hash})))
