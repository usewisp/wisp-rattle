import assert from 'node:assert/strict'
import { require, hasher, privacycash } from './reference.mjs'
import { n, k, count, measure } from './benchmark.mjs'

const BN = require('bn.js')
const { depth, MerkleTree } = privacycash()
function decimal(steps, warmup) {
  let a = '1'
  for (let i = 0; i < steps; i++) a = hasher.poseidonHashString([a, warmup ? '7' : String(i)])
  return a
}
// The package's numeric API still serializes its BN arguments internally.
function numeric(steps, warmup) {
  let a = new BN(1)
  for (let i = 0; i < steps; i++) a = hasher.poseidonHashBN([a, new BN(warmup ? 7 : i)])
  return a
}
decimal(2000, true)
const [chain_digest, ns_per_hash] = measure(() => decimal(n, false), n)
numeric(2000, true)
const [bn, bn_ns_per_hash] = measure(() => numeric(n, false), n)
assert.equal(bn.toString(), chain_digest)

const leaves = Array.from({length:count}, (_,i) => String(i+1))
let tree
const [root, build_ns] = measure(() => {
  tree = new MerkleTree(depth, hasher, leaves)
  return tree.root()
})
const { pathIndices, pathElements } = tree.path(count-1)
const [verified, verify_ns] = measure(() => {
  let a = leaves[count-1]
  for (let i = 0; i < depth; i++) {
    const b = pathElements[i]
    a = hasher.poseidonHashString(pathIndices[i] ? [b,a] : [a,b])
  }
  return a === root
})
assert(verified)
// One synthetic note, from a reduced scalar and decoded mint. Four hashes.
function note() {
  const hash = xs => hasher.poseidonHashString(xs)
  const commitment = hash(['1',hash(['1']),'42','11111111111111111111111111111112'])
  const signature = hash(['1',commitment,'1'])
  return {commitment, nullifier:hash([commitment,'1',signature])}
}
note()
const [digests, note_ns] = measure(note)
console.log(JSON.stringify({impl:'hasher.rs 0.2.1 + privacycash 1.2.3 ' + process.version,
  n, chain_digest, ns_per_hash, raw_ns_per_hash:null, bn_ns_per_hash,
  depth, k, leaves:count, root, build_ns, verify_ns, verified, ...digests, note_ns}))
