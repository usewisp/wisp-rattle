// Dump section payloads, including custom names. No third-party decoder needed.
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { strict as assert } from 'node:assert'

const hash = b => createHash('sha256').update(b).digest('hex')
const names = ['custom', 'type', 'import', 'function', 'table', 'memory',
  'global', 'export', 'start', 'element', 'code', 'data', 'data_count', 'tag']
const bytes = readFileSync(process.argv[2] || 'prover.wasm')
const mod = new WebAssembly.Module(bytes)
const imports = WebAssembly.Module.imports(mod)
console.log('bytes', bytes.length, 'sha256', hash(bytes))
console.log('imports', JSON.stringify(imports))
console.log('exports', JSON.stringify(WebAssembly.Module.exports(mod)))
assert.deepEqual(imports, [])
let pos = 8
function uleb() {
  let val = 0
  for (let i = 0; i < 5; i++) {
    const b = bytes.readUInt8(pos++)
    val += (b & 127) * 128 ** i
    if (b < 128) return val
  }
  throw Error('bad u32')
}
function string() {
  const n = uleb()
  const start = pos
  pos += n
  return bytes.toString('utf8', start, pos)
}
console.log('payload_offset length section sha256')
while (pos < bytes.length) {
  const id = bytes[pos++]
  const length = uleb()
  const start = pos
  const end = start + length
  const name = id ? names[id] : 'custom/' + string()
  const payload = bytes.subarray(start, end)
  console.log(start, length, name, hash(payload))
  if (id === 5) {
    assert.equal(uleb(), 1)
    const flags = uleb()
    assert.equal(flags & ~1, 0)
    console.log('  pages initial', uleb(), 'maximum', flags & 1 ? uleb() : 'unspecified')
  }
  if (name === 'custom/producers') {
    for (let n = uleb(); n; n--) {
      const field = string()
      for (let m = uleb(); m; m--) console.log(' ', field, string(), string())
    }
  }
  if (name === 'custom/target_features') {
    for (let n = uleb(); n; n--) console.log(' ', String.fromCharCode(bytes[pos++]) + string())
  }
  if (id === 11) {
    for (const m of payload.toString('latin1').matchAll(/[ -~]+?\.rs/g)) {
      console.log('  source', start + m.index, JSON.stringify(m[0]))
    }
  }
  pos = end
}
