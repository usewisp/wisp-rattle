// Test-only browser bundle. Keep the installed distribution untouched.
const fs = require('node:fs')
const path = require('node:path')
const dir = path.dirname(require.resolve('snarkjs'))
let js = fs.readFileSync(path.join(dir,'snarkjs.js'),'utf8').split('//# sourceMappingURL=')[0]
function patch(before, after, count=1) {
  if (js.split(before).length !== count+1) throw Error('Unexpected snarkjs build at '+before)
  js = js.replaceAll(before,after)
}
patch('const r = curve.Fr.random();','const r = curve.Fr.e(123456789n);')
patch('const s = curve.Fr.random();','const s = curve.Fr.neg(curve.Fr.e(987654321n));')
patch('concurrency = navigator.hardwareConcurrency;', 'concurrency = globalThis.workerLimit || navigator.hardwareConcurrency;',2)
fs.writeFileSync('race3/snark-test.js','// Modified for synthetic tests only. Fixed Groth16 blinders and optional worker limit.\n'+js)
fs.copyFileSync(path.join(dir,'../COPYING'),'race3/COPYING')
