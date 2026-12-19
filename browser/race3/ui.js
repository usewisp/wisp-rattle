'use strict'
const el=id=>document.getElementById(id)
const labels={snarkjs:'snarkjs',rust:'rustc WebAssembly',rattle:'Rattle → WebAssembly'}
for(const [id,label] of Object.entries(labels)) {
  el('rows').insertAdjacentHTML('beforeend','<div class="row" id="'+id+'"><div class="lane"><strong>'+label+'</strong><div class="bar"><div></div></div></div><div class="checked">—</div><div class="time">—</div></div>')
}
function statusText(message) {
  el('status').textContent=message
  console.log(message)
}
let cached
async function setup() {
  if(!cached) cached=await fixture(statusText)
  return cached
}
function render(results) {
  const slowest=Math.max(1,...Object.values(results).map(r=>r.median||0))
  let done=0
  for(const id of Object.keys(labels)) {
    const r=results[id]
    const n=r?.samples.length||0
    done+=n+Number(!!r?.warmup)
    const row=el(id)
    row.querySelector('.checked').textContent=n?'✓ '+n+' / 5':'—'
    row.querySelector('.time').textContent=n?Math.round(r.median).toLocaleString('en-US')+' ms':'—'
    row.querySelector('.bar div').style.width=(n?100*r.median/slowest:0)+'%'
  }
  el('progress').style.width=100*done/18+'%'
}
async function race(limit=Number(el('limit').value)) {
  el('limit').value=String(limit)
  el('run').disabled=el('limit').disabled=true
  el('proof').hidden=true
  el('proof').open=false
  render({})
  try {
    const f=await setup()
    const report=await measure(f,limit,undefined,5,({name,i,results,sample})=>{
      if(sample) render(results)
      else statusText(labels[name]+' · '+(i?'Proof '+i+' of 5':'Warming up'))
    })
    statusText('All 18 proofs verified and matched byte for byte, including warm-ups.')
    el('details').textContent='Median of five · '+report.count+' workers per Wasm lane · '+report.snarkWorkers+' snarkjs workers · Shorter bars are faster.'
    el('proof').hidden=false
    el('proof').querySelector('pre').textContent=report.proof+'\n'+report.signals
    return report
  } catch(e) {
    statusText('Run stopped — '+e.message)
    throw e
  } finally {
    el('run').disabled=el('limit').disabled=false
    el('run').textContent='Run again ↻'
  }
}
el('run').onclick=()=>race().catch(console.error)
