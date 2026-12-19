'use strict'
const median=values=>values.toSorted((a,b)=>a-b)[Math.floor(values.length/2)]
const decoder=new TextDecoder('utf8',{fatal:true})
function bytesEqual(a,b) {return a.length===b.length && a.every((v,i)=>v===b[i])}
async function checked(f,engine,reference) {
  const start=performance.now()
  let raw,proof,publicSignals,stages
  if(engine) {
    raw=await engine.prove()
    proof=JSON.parse(decoder.decode(raw.proof))
    publicSignals=JSON.parse(decoder.decode(raw.publicSignals))
    stages=raw.stages
  } else {
    ;({proof,publicSignals}=await snarkjs.groth16.prove(f.z,f.witness))
  }
  const ms=performance.now()-start
  const verified=await snarkjs.groth16.verify(f.vk,publicSignals,proof)
  if(!verified || JSON.stringify(publicSignals)!==JSON.stringify(f.signals)) throw Error('Invalid proof or public output')
  if(!raw) {
    const encode=x=>new TextEncoder().encode(JSON.stringify(x,null,1))
    raw={proof:encode(proof),publicSignals:encode(publicSignals)}
  }
  for(const k of ['proof','publicSignals']) {
    if(!reference[k]) reference[k]=raw[k]
    if(!bytesEqual(reference[k],raw[k])) throw Error('Different '+k+' bytes')
  }
  return {ms,verified,matched:true,stages}
}
async function measure(f,limit,lanes=['rust','rattle','snarkjs'],samples=5,progress=()=>{}) {
  const count=limit || Math.min(navigator.hardwareConcurrency || 1,8)
  const engines={},reference={},results={}
  globalThis.workerLimit=limit
  const curve=await snarkjs.curves.getCurveFromName('bn128')
  try {
    for(const name of lanes) {
      if(name!=='snarkjs') engines[name]=await pool(name,f,count)
      results[name]={samples:[]}
    }
    for(let i=0;i<=samples;i++) {
      for(let j=0;j<lanes.length;j++){
        const name=lanes[(i+j)%lanes.length]
        progress({name,i,results})
        const sample=await checked(f,engines[name],reference)
        const row=results[name]
        if(!i) row.warmup=sample
        else row.samples.push(sample)
        row.median=median(row.samples.map(s=>s.ms))
        progress({name,i,results,sample})
      }
    }
    for(const [name,engine] of Object.entries(engines)) results[name].memory=await engine.used()
    return {limit:limit||'default',hardware:navigator.hardwareConcurrency,count,snarkWorkers:curve.tm.concurrency,
      results,proof:decoder.decode(reference.proof),signals:decoder.decode(reference.publicSignals)}
  } finally {
    Object.values(engines).forEach(e=>e.close())
    await curve.terminate()
    globalThis.workerLimit=undefined
  }
}
