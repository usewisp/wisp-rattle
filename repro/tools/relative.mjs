// Optional literal no-leading-slash policy, for the pinned build only.
// Keep each Rust string's length, alignment and all data references intact.
import { readFileSync, writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
const path = process.argv[2]
const bytes = readFileSync(path)
const digest = () => createHash('sha256').update(bytes).digest('hex')
assert.equal(digest(), '1e5c596f95d3ab1b6078990b52ceef96d95f4d764c1bf4296abbf1c1a6f2dd46')
for (const offset of [127339, 127412, 127507, 127661, 127803, 127884]) {
  assert.equal(bytes.toString('ascii', offset, offset + 5), '/rust')
  bytes[offset] = 32
}
assert(WebAssembly.validate(bytes))
assert.equal(digest(), '4eb4fc242496e14603b25b9c6f8d03c0081de4c50ffab38334f3344044fbd7fa')
writeFileSync(path, bytes)
