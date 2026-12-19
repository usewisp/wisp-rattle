import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
const file = new URL('../wasm/target/wasm32-unknown-unknown/release/wisp_poseidon_wasm.wasm', import.meta.url)
const { instance } = await WebAssembly.instantiate(readFileSync(process.env.WASM_FILE ?? file))
export const wasm = instance.exports
const ptr = wasm.buffer()
// Growth during a tree build can detach an earlier view.
export function io() { return Buffer.from(wasm.memory.buffer, ptr, 1024) }
export function put(slot, value) {
  const bytes = Buffer.from(BigInt(value).toString(16).padStart(64,'0'), 'hex')
  assert.equal(bytes.length, 32)
  bytes.reverse().copy(io(), slot*32)
}
export function get(slot) {
  return BigInt('0x'+Buffer.from(io().subarray(slot*32, slot*32+32)).reverse().toString('hex')).toString()
}
export function output(len) { return io().toString('ascii',0,len) }
export function decimal(values) {
  const mem = io()
  for (let i=0; i<values.length; i++) {
    const s = values[i]
    assert(s.length <= 127)
    mem[i*128] = s.length
    mem.write(s,i*128+1,'ascii')
  }
  const len = wasm.hash_decimal(values.length)
  return len ? output(len) : 'reject'
}
export function load(leaves) {
  wasm.reset(leaves.length)
  for (const leaf of leaves) {
    put(0,leaf)
    wasm.push_leaf()
  }
}
