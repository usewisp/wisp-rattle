import {readFileSync,appendFileSync} from 'node:fs'
import {Worker} from 'node:worker_threads'
import {engine,pool,workerMain} from './pool.mjs'
import {chromium} from './browser.mjs'

async function measure(module,WorkerClass,n,compact,count,chunked){
  const now=()=>performance.now()
  const decimal=a=>BigInt('0x'+Array.from(a).reverse().map(b=>b.toString(16).padStart(2,'0')).join('')).toString()
  const input=new Uint8Array((n+20000)*32)
  const words=new DataView(input.buffer)
  for(let i=0;i<n+20000;i++){
    words.setUint32(32*i,i+1,true)
    words.setUint32(32*i+28,i+1,true)
  }
  const watch=Array.from({length:Math.min(n,16)},(_,j)=>Math.floor((n-1)*j/(Math.min(n,16)-1||1)))
  const leaves=input.subarray(0,n*32)
  const main=engine(module)
  const {call,view,api,enter}=main
  let start=now()
  const workers=count?await pool(module,count,WorkerClass,engine,workerMain):null
  const init=now()-start
  start=now()
  let built
  try{
    built=chunked?await workers.chunked(main,leaves,watch):workers?await workers.build(main,leaves,watch,compact):{root:enter(0,compact,leaves,watch),workerBytes:0}
  }finally{workers?.close()}
  const build=now()-start
  const root=decimal(built.root)
  const row={n,layout:compact?'compact':'full',count,init,build,root,bytes:api.bytes(),mainHeap:main.heap(),workerHeap:built.workerBytes}
  start=now()
  for(let j=0;j<10000;j++)view(call(6,0,watch[j%watch.length])).slice()
  row.pathUs=(now()-start)/10
  for(const i of watch){
    call(6,0,i)
    call(8,0,i)
  }
  const target=leaves.subarray((n-1)*32)
  start=now()
  for(let j=0;j<10000;j++){
    view(32).set(target)
    if(call(7)!==n)throw Error('lookup')
  }
  row.lookupUs=(now()-start)/10
  if(count===8 || count===0){
    start=now()
    const saved=view(call(4)).slice()
    row.save=now()-start
    row.snapshot=saved.length
    for(const k of [1000,20000]){
      call(9)
      start=now()
      view(saved.length).set(saved)
      const restored=view(call(5)).slice()
      const elapsed=now()-start
      if(k===1000)row.load=elapsed
      if(decimal(restored)!==root)throw Error('load')
      const extra=input.subarray(n*32,(n+k)*32)
      const before=api.counter?[0,1,2].map(i=>api.counter(i)):[]
      start=now()
      const updated=enter(3,compact,extra,[k-1])
      row['append'+k]=now()-start
      if(api.counter){
        const delta=before.map((x,i)=>(api.counter(i)-x)>>>0)
        ;[row['alloc'+k],row['realloc'+k],row['requested'+k]]=delta
      }
      row['root'+k]=decimal(updated)
      row['growth'+k]=api.bytes()-row.bytes
      for(const i of [...watch,n+k-1]){call(6,0,i);call(8,0,i)}
    }
    row.endHeap=main.heap()
  }
  return row
}

const mode=process.argv[2]
const chunked=process.argv[5]==='chunked'
const bytes=readFileSync(process.env.WASM_FILE||'wasm/target/wasm32-unknown-unknown/release/wisp_tree_wasm.wasm')
async function run(fn,version){
  for(const n of process.argv[3]?[+process.argv[3]]:[100000,1000000]){
    for(const compact of chunked?[true]:[true,false]){
      for(const w of process.argv[4]?[+process.argv[4]]:[8,4,2,1]){
        const row={mode,version,chunked,...await fn(n,compact,w,chunked)}
        console.log(JSON.stringify(row))
        appendFileSync(row.alloc1000!==undefined?'measurements/meter.jsonl':chunked?'measurements/chunked.jsonl':'measurements/wasm.jsonl',JSON.stringify(row)+'\n')
      }
    }
  }
}
if(mode==='node'){
  const module=await WebAssembly.compile(bytes)
  await run((...args)=>measure(module,Worker,...args),process.version)
}else if(mode==='chromium')await chromium(async(page,version)=>{
  await page.addScriptTag({content:[engine,pool,workerMain,measure].join('\n')})
  await page.evaluate(async s=>{globalThis.compiled=await WebAssembly.compile(Uint8Array.fromBase64(s))},bytes.toString('base64'))
  await run((...args)=>page.evaluate(args=>measure(compiled,Worker,...args),args),version)
})
else throw Error('expected node or chromium')
