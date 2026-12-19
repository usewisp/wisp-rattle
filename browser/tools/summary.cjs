// Human-readable table from the checked raw samples.
const {runs}=require('../out/race3.json')
const ms=x=>x.toLocaleString('en-US',{minimumFractionDigits:1,maximumFractionDigits:1})
const stage=(samples,k)=>ms(samples.map(s=>s.stages[k]).toSorted((a,b)=>a-b)[2])
const order=r=>r.limit==='default'?Infinity:r.limit
const sorted=runs.toSorted((a,b)=>order(a)-order(b))
console.log('| Workers | snarkjs | rustc Wasm | Rattle translated | Rattle / rustc |')
console.log('|---|---:|---:|---:|---:|')
for(const {limit,results:{snarkjs,rust,rattle}} of sorted){
  console.log('|',limit,'|',ms(snarkjs.median),'|',ms(rust.median),'|',ms(rattle.median),'|',(rattle.median/rust.median).toFixed(2)+'× |')
}
console.log('\n| Workers | Lane | Parse | Cosets | H | Windows | Finish |')
console.log('|---|---|---:|---:|---:|---:|---:|')
for(const {limit,results} of sorted){
  for(const name of ['rust','rattle']){
    const stages=['parse','cosets','H','windows','finish'].map(k=>stage(results[name].samples,k))
    console.log('|',limit,'|',name==='rust'?'rustc':'Rattle','|',stages.join(' | '),'|')
  }
}
