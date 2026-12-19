import { readFileSync } from 'node:fs'
const { instance } = await WebAssembly.instantiate(readFileSync('target/profile.wasm'))
const { profile } = instance.exports
const results = []
for (let kind=0;kind<9;kind++) {
  const n = kind >= 5 && kind <= 7 ? 50000 : 300
  profile(kind,n)
  const samples = Array.from({length:5}, () => {
    const t = process.hrtime.bigint()
    profile(kind,n)
    return Number(process.hrtime.bigint()-t)/n
  })
  results.push(Math.round(samples.sort((a,b)=>a-b)[2]))
}
console.log(JSON.stringify(results))
