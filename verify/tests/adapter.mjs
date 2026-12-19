// Boundary tests for the JSON adapter against the supplied public example.
import { readFileSync } from "node:fs"
import { strict as assert } from "node:assert"
import { createVerifier } from "../tools/verify.mjs"

const load = name => JSON.parse(readFileSync("../groth16/run/" + name + ".json"))
const key = load("verification_key")
const proof = load("proof")
const inputs = load("public")
const wasm = readFileSync("target/verify.wasm")
const q = 21888242871839275222246405745257275088696311157297823662689037894645226208583n
const r = 21888242871839275222246405745257275088548364400416034343698204186575808495617n

for (const prepared of [false, true]) {
  const verify = await createVerifier(wasm, key, { prepared })
  assert(verify(inputs, proof))
  for (const value of [r, r + BigInt(inputs[0]), -1n, 1n << 256n, null, 1, "00", "1.0", " 1", "+1", "1\n", "0xff"]) {
    assert.equal(verify([value, ...inputs.slice(1)], proof), false)
  }
  const bad = [
    { curve: "bn254" },
    { protocol: "plonk" },
    { pi_a: [BigInt(proof.pi_a[0]) + q, ...proof.pi_a.slice(1)] },
    { pi_a: ["0", "0", "1"] },
    { pi_b: [...proof.pi_b.slice(0, 2), ["1", "1"]] },
    { pi_b: [proof.pi_b[0].slice(1), ...proof.pi_b.slice(1)] },
    { pi_c: proof.pi_c.slice(0, 2) },
    { pi_c: [...proof.pi_c, "0"] }
  ]
  for (const change of bad) assert.equal(verify(inputs, { ...proof, ...change }), false)
  assert.equal(verify(inputs, null), false)
  assert.equal(verify([...inputs, "0"], proof), false)
  assert(verify(inputs.map(BigInt), proof))
}
for (const change of [
  { nPublic: 6 }, { IC: key.IC.slice(1) }, { vk_alpha_1: ["1", "1", "1"] },
  { vk_gamma_2: [...key.vk_gamma_2.slice(0, 2), ["0", "0"]] },
  { vk_delta_2: [[q, "0"], ...key.vk_delta_2.slice(1)] }
]) {
  await assert.rejects(createVerifier(wasm, { ...key, ...change }), TypeError)
}
console.log("JSON boundary tests passed")
