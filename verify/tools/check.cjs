const fs=require('node:fs')
const {spawnSync}=require('node:child_process')
const {generate,cases}=require('./fixtures.cjs')
const assert=require('node:assert/strict')
function u32(x){const b=Buffer.alloc(4);b.writeUInt32LE(x);return b}
function frame(x){return [u32(x.length),x]}
async function run(){
  const {groups,prime}=await generate()
  const pairs=Number(process.argv[2]??250)
  await cases(groups,prime,pairs)
  const input=Buffer.concat([u32(groups.length),...groups.flatMap(g=>[...frame(g.key),u32(g.cases.length),
    ...g.cases.flatMap(c=>[...frame(c.signals),...frame(c.proof),u32(+c.expected)])])])
  const summary={pairs,groups:groups.map(g=>({signals:g.signals.length,cases:g.cases.length,accepted:g.cases.filter(c=>c.expected).length}))}
  for(const [name,exe] of [['rustc','target/release/bench'],['rattle','target/bench-rattle']]){
    const r=spawnSync('bash',['-o','pipefail','-c','cat | /usr/bin/time -f %M "$1"','test',exe],{input})
    assert.equal(r.status,0,r.stderr.toString())
    const result=JSON.parse(r.stdout)
    assert.equal(result.correct,groups.reduce((a,g)=>a+g.cases.length,0))
    result.peak_rss_kib=Number(r.stderr.toString().trim())
    summary[name]=result
    console.log(name,result.correct,result.accepted,result.batches)
  }
  summary.wasm=await require("./browser.cjs").compare(groups)
  if(pairs===250)fs.writeFileSync('measurements/native.json',JSON.stringify(summary,null,2)+'\n')
}
run().catch(e=>{console.error(e);process.exitCode=1}).finally(async()=>globalThis.curve_bn128?.terminate())
