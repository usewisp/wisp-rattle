import { createRequire } from 'node:module'
import assert from 'node:assert/strict'

export const require = createRequire(import.meta.url)
export const p = 21888242871839275222246405745257275088548364400416034343698204186575808495617n
assert.equal(require('@lightprotocol/hasher.rs/package.json').version, '0.2.1')
export const hasher = await require('@lightprotocol/hasher.rs').WasmFactory.getInstance()
