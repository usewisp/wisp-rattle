// Keep the host functions self-contained for an offline page or worker.
export function engine(module) {
  const api=new WebAssembly.Instance(module).exports
  function view(size){
    const offset=api.buffer(size)>>>0
    if(!offset)throw Error('buffer')
    return new Uint8Array(api.memory.buffer,offset,size)
  }
  function call(...args){
    const result=api.run(...args)>>>0
    if(!result)throw Error('tree operation failed '+args[0])
    return result
  }
  function enter(op,compact,input,watch=[],parts=[]){
    const n=input.length/32
    if(!Number.isInteger(n))throw Error('partial leaf')
    let offset=input.length
    if(op===13){
      call(11,0,n)
      for(let pos=0;pos<input.length;pos+=4096*32){
        const chunk=input.subarray(pos,pos+4096*32)
        view(chunk.length).set(chunk)
        call(12)
      }
      offset=0
    }
    let end=offset+watch.length*4
    const dst=view(end+parts.reduce((n,x)=>n+x.length,0))
    if(offset)dst.set(input)
    const data=new DataView(dst.buffer,dst.byteOffset)
    watch.forEach((i,j)=>{
      if(!Number.isInteger(i)||i<0||i>=n)throw Error('index')
      data.setUint32(offset+4*j,i,true)
    })
    for(const x of parts){dst.set(x,end);end+=x.length}
    return view(call(op,+compact,n,watch.length)).slice()
  }
  return {enter,call,view,api,heap:()=>api.memory.buffer.byteLength}
}

function workerMain(engine){
  const node=typeof require==='function'
  const port=node?require('node:worker_threads').parentPort:self
  let instance
  function recv({module,input,watch,compact}){
    if(module){instance=engine(module);port.postMessage(true);return}
    const part=instance.enter(1,compact,input,watch)
    port.postMessage({part,heap:instance.heap()},[part.buffer])
  }
  if(node)port.on('message',recv)
  else port.onmessage=e=>recv(e.data)
}

export async function pool(module,count,WorkerClass,engine,workerMain){
  if(!Number.isInteger(count)||count<1)throw Error('worker count')
  const node=typeof window==='undefined'
  const script='('+workerMain+')('+engine+')'
  const url=node?script:URL.createObjectURL(new Blob([script],{type:'text/javascript'}))
  const workers=Array.from({length:count},()=>new WorkerClass(url,node?{eval:true}:{}))
  const send=(worker,data,transfer=[])=>new Promise((resolve,reject)=>{
    if(node){
      const error=e=>reject(e)
      worker.once('error',error)
      worker.once('message',msg=>{worker.off('error',error);resolve(msg)})
    }else{
      worker.onmessage=e=>resolve(e.data)
      worker.onerror=e=>reject(Error(e.message))
    }
    worker.postMessage(data,transfer)
  })
  const close=()=>{for(const worker of workers)worker.terminate();if(!node)URL.revokeObjectURL(url)}
  try{await Promise.all(workers.map(w=>send(w,{module})))}catch(e){close();throw e}
  // Buffer.slice in Node would transfer the caller's storage. Take a
  // Uint8Array view first so slice always creates an owned copy.
  function packed(input){
    if(!(input instanceof Uint8Array)||input.length%32)throw Error('packed leaves')
    return new Uint8Array(input.buffer,input.byteOffset,input.byteLength)
  }
  async function build(main,input,watch,compact){
    input=packed(input)
    const size=4096
    const n=input.length/32
    const blocks=Math.ceil(n/size)
    const results=await Promise.all(workers.map((worker,i)=>{
      const lo=Math.floor(blocks*i/count)*size
      const hi=Math.min(n,Math.floor(blocks*(i+1)/count)*size)
      if(hi<=lo)return {part:new Uint8Array(),heap:0}
      const bytes=input.slice(lo*32,hi*32)
      const local=watch.filter(x=>lo<=x&&x<hi).map(x=>x-lo)
      return send(worker,{input:bytes,watch:local,compact},[bytes.buffer])
    }))
    const root=main.enter(2,compact,input,watch,results.map(r=>r.part))
    return {root,workerBytes:results.reduce((n,r)=>n+r.heap,0)}
  }
  // Bound the in-flight input to one aligned block per worker. Keep
  // only the compact results and stage the main copy in short writes.
  async function chunked(main,input,watch){
    input=packed(input)
    const size=4096
    const n=input.length/32
    const parts=new Array(Math.ceil(n/size))
    let next=0
    const heaps=await Promise.all(workers.map(async worker=>{
      let heap=0
      while(next<parts.length){
        const i=next++
        const lo=size*i
        const hi=Math.min(n,lo+size)
        const bytes=input.slice(lo*32,hi*32)
        const local=watch.filter(x=>lo<=x&&x<hi).map(x=>x-lo)
        const res=await send(worker,{input:bytes,watch:local,compact:true},[bytes.buffer])
        parts[i]=res.part
        heap=res.heap
      }
      return heap
    }))
    const root=main.enter(13,true,input,watch,parts)
    return {root,workerBytes:heaps.reduce((a,b)=>a+b,0)}
  }
  return {build,chunked,close}
}
export {workerMain}
