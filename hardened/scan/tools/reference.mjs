import { createRequire } from 'node:module'
import { dirname, join } from 'node:path'
import assert from 'node:assert/strict'

export const require = createRequire(import.meta.url)
export const p = 21888242871839275222246405745257275088548364400416034343698204186575808495617n
assert.equal(require('@lightprotocol/hasher.rs/package.json').version, '0.2.1')
export const hasher = await require('@lightprotocol/hasher.rs').WasmFactory.getInstance()

export function privacycash() {
  const dist = dirname(require.resolve('privacycash'))
  assert.equal(require(join(dist, '../package.json')).version, '1.2.3')
  const load = path => require(join(dist, path + '.js'))
  return {
    Utxo: load('models/utxo').Utxo,
    Keypair: load('models/keypair').Keypair,
    MerkleTree: load('utils/merkle_tree').MerkleTree,
    depth: load('utils/constants').MERKLE_TREE_DEPTH,
    mintField: load('utils/utils').getMintAddressField,
    PublicKey: require('@solana/web3.js').PublicKey,
  }
}
