'use strict'
// This function is also the source of each dedicated worker.
function backend({module,constants,z,witness,id,count}) {
  const api=new WebAssembly.Instance(module).exports
  const encode=x=>new TextEncoder().encode(JSON.stringify(x,null,1))
  const size=65536*32
  let h
  if (constants) {
    const ram=new Uint8Array(api.memory.buffer,api.ram())
    const offset=4<<20, scratch=28<<20
    const inputSize=4+z.length+witness.length
    if(offset+inputSize>scratch) throw Error('Input exceeds guest slot')
    ram.set(constants)
    new DataView(ram.buffer,ram.byteOffset+offset).setUint32(0,z.length,true)
    ram.set(z,offset+4)
    ram.set(witness,offset+4+z.length)
    function stage(cmd,index,len,inputs=[]) {
      if(len+4>12<<20) throw Error('Stage exceeds guest slot')
      ram.set([cmd,index,count,0],scratch)
      let pos=scratch+4
      for(const bytes of inputs) { ram.set(bytes,pos); pos+=bytes.length }
      const n=api.run(scratch,len+4)
      if(n<=0 || n>len) throw Error('Bad stage length '+n)
      return ram.slice(scratch+4,scratch+4+n)
    }
    function finish(records) {
      const raw=stage(4,0,h.length+records.length,[h,records])
      if(raw.length!==480) throw Error('Bad coordinate count')
      const values=[]
      for(let pos=0;pos<raw.length;pos+=32) {
        let n=0n
        for(let j=31;j>=0;j--) n=n*256n+BigInt(raw[pos+j])
        values.push(n.toString())
      }
      const [a,b,c,d,e,f,g,i,...signals]=values
      return {proof:encode({pi_a:[a,b,'1'],pi_b:[[c,d],[e,f],['1','0']],
        pi_c:[g,i,'1'],protocol:'groth16',curve:'bn128'}),publicSignals:encode(signals)}
    }
    return {
      prepare(){api.prepare(offset,inputSize)},
      coset:i=>stage(1,i,size),
      makeH:abc=>stage(2,0,3*size,abc),
      windows(bytes){h=bytes; return stage(3,id,size,[h])},
      finish,
      used:()=>Number(api.used())
    }
  }
  function put(slot,bytes) {
    const ptr=api.reserve(slot,bytes.length)
    new Uint8Array(api.memory.buffer,ptr,bytes.length).set(bytes)
  }
  function read(ptr,n=api.output_len()) {
    if(!ptr) throw Error('rustc prover rejected stage')
    return new Uint8Array(api.memory.buffer,ptr,n).slice()
  }
  put(0,z)
  put(1,witness)
  function blinder(slot,x){
    const bytes=new Uint8Array(32)
    for(let i=0;i<32;i++,x>>=8n) bytes[i]=Number(x&255n)
    put(slot,bytes)
  }
  blinder(2,123456789n)
  blinder(3,21888242871839275222246405745257275088548364400416034343698204186575808495617n-987654321n)
  return {
    prepare(){if(!api.prepare(0,1)) throw Error('Invalid setup')},
    coset:i=>read(api.coset(i)),
    makeH(abc){abc.forEach((v,i)=>put(4+i,v)); return read(api.make_h())},
    windows(bytes){put(4,bytes); return read(api.windows(id,count))},
    finish(records){
      put(5,records)
      return {proof:read(api.finish()),publicSignals:read(api.public_ptr(),api.public_len())}
    },
    used:()=>api.memory.buffer.byteLength
  }
}
function serve() {
  let actions
  self.onmessage=({data:{name,arg}})=>{
    try {
      if(name==='init') actions=backend(arg)
      const result=name==='init'?undefined:actions[name](arg)
      const transfer=result instanceof Uint8Array ? [result.buffer] :
        result?.proof ? [result.proof.buffer,result.publicSignals.buffer] : []
      self.postMessage({result},transfer)
    } catch(e) { self.postMessage({error:name+' '+e.stack}) }
  }
}
function client(url,id) {
  const worker=new Worker(url,{name:'prover-'+id})
  let pending
  worker.onerror=e=>pending?.reject(Error(e.message))
  worker.onmessage=({data:{result,error}})=>{
    if(error) pending.reject(Error(error))
    else pending.resolve(result)
    pending=null
  }
  const call=(name,arg,transfer=[])=>new Promise((resolve,reject)=>{
    if(pending) throw Error('Concurrent request')
    pending={resolve,reject}
    worker.postMessage({name,arg},transfer)
  })
  call.close=()=>worker.terminate()
  return call
}
function asset(name) { return Uint8Array.fromBase64(assets[name]) }

async function pool(name,fixture,count,local=false) {
  const module=await WebAssembly.compile(asset(name))
  const constants=name==='rust'?null:asset('data')
  const url=URL.createObjectURL(new Blob([backend.toString(),'\n(',serve.toString(),')()'],{type:'text/javascript'}))
  const {z,witness}=fixture
  const calls=[]
  const close=()=>{for(const c of calls)c.close(); URL.revokeObjectURL(url)}
  try {
    await Promise.all(Array.from({length:count},async(_,id)=>{
      const arg={module,constants,z,witness,id,count}
      if(local) {
        const actions=backend(arg)
        const call=async(k,x)=>actions[k](x)
        call.close=()=>{}
        calls.push(call)
      } else {
        const call=client(url,id)
        calls.push(call)
        await call('init',arg)
      }
    }))
  } catch(e) {close(); throw e}
  const first=calls[0]
  async function prove() {
    const stages={}
    let start=performance.now()
    function mark(k) {const t=performance.now(); stages[k]=t-start; start=t}
    await Promise.all(calls.map(c=>c('prepare')))
    mark('parse')
    const abc=[]
    await Promise.all(calls.map(async(c,id)=>{
      for(let i=id;i<3;i+=count) abc[i]=await c('coset',i)
    }))
    mark('cosets')
    const h=await first('makeH',abc,abc.map(v=>v.buffer))
    mark('H')
    const parts=await Promise.all(calls.map((c,id)=>c('windows',h,id===count-1?[h.buffer]:[])))
    mark('windows')
    const records=new Uint8Array(parts.reduce((n,v)=>n+v.length,0))
    parts.forEach((v,id)=>{
      if(v.length%193) throw Error('Truncated window')
      for(let j=0;j<v.length;j+=193) records.set(v.subarray(j,j+193),id*193+j*count)
    })
    const result=await first('finish',records,[records.buffer])
    mark('finish')
    return {...result,stages}
  }
  return {prove,close,used:()=>Promise.all(calls.map(c=>c('used')))}
}
