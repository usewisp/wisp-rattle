// Functions are self-contained for use in an offline page and blob workers.
export function engine(module,sig,hybrid=false){
 const x=new WebAssembly.Instance(module).exports
 function load(b){
  const ptr=x.buffer(b.length)
  if(!ptr)throw Error("buffer allocation failed")
  new Uint8Array(x.memory.buffer,ptr,b.length).set(b)
 }
 load(sig)
 const viewing=hybrid?new Uint8Array(x.memory.buffer,x.derive(),32).slice():null
 if(hybrid)load(sig)
 if(!x.init())throw Error('invalid signature length')
 return {viewing,clear(){x.clear();viewing?.fill(0)},
  scan(b){load(b);const n=x.scan();if(n<0)throw Error('scan failed '+n);return n},
  scanPadded(b){
   load(b)
   const len=x.scan_padded()
   if(len<0)throw Error('padded scan failed')
   return new Uint8Array(x.memory.buffer,x.results(),len).slice()
  },
  finish(){
   const len=x.finish()
   if(len<0)throw Error('hash failed')
   return new Uint8Array(x.memory.buffer,x.results(),len).slice()
  }
 }
}

export async function runtime(mode,bytes,sig,wasm,engine,spawn,ref){
 const view=new DataView(bytes.buffer,bytes.byteOffset,bytes.length)
 const hex=a=>Array.from(a,x=>x.toString(16).padStart(2,'0')).join('')
 function each(cb){
  for(let p=0;p<bytes.length;){
   const i=view.getUint32(p,true),end=p+8+view.getUint32(p+4,true)
   cb(i,p,end)
   p=end
  }
 }
 let scan,finish,close=()=>{}
 if(mode==='sdk'){
  const {service,hasher,PublicKey}=await ref(sig)
  const records=[]
  each((i,p,end)=>records.push([i,hex(bytes.subarray(p+8,end))]))
  let hits
  scan=async()=>{
   hits=[]
   for(const [i,text] of records){
    try{
     const note=await service.decryptUtxo(text,hasher)
     hits.push([i,note])
    }catch(e){if(e.wispOwnedNote)throw Error("owned decode failed at "+i)}
   }
  }
  finish=async()=>{
   const out=new Uint8Array(149*hits.length)
   let p=0
   function le(n,len){
    let x=BigInt(n)
    for(let k=0;k<len;k++){out[p++]=Number(x&255n);x>>=8n}
    if(x)throw Error('overflow')
   }
   for(const [i,note] of hits){
    le(i,4);le(note.version==='v2'?2:1,1);le(note.index,8)
    le(note.amount.toString(),8);le(note.blinding.toString(),32)
    out.set(new PublicKey(note.mintAddress).toBytes(),p);p+=32
    note.index=i
    le(note.getCommitment(),32);le(await note.getNullifier(),32)
   }
   return out
  }
 }else{
  const module=await WebAssembly.compile(wasm)
  if(mode==='workers'){
   const pool=await spawn(module,sig,engine.toString())
   scan=()=>pool.scan(bytes)
   finish=pool.finish
   close=pool.close
  }else{
   const core=engine(module,sig,mode==='hybrid')
   scan=()=>core.scan(bytes)
   finish=()=>core.finish()
   if(mode==='hybrid'){
    const key=await crypto.subtle.importKey('raw',core.viewing,{name:'AES-GCM'},false,['decrypt'])
    const compact=new Uint8Array(bytes.length)
    scan=async()=>{
     let p=0,n=0
     while(p<bytes.length){
      const pending=[]
      for(let j=0;j<128&&p<bytes.length;j++){
       const start=p,base=p+8
       p=base+view.getUint32(p+4,true)
       const row=bytes.subarray(start,p)
       if(p-base<36||view.getBigUint64(base)!==2n){pending.push(row);continue}
       const data=new Uint8Array(p-base-20)
       data.set(bytes.subarray(base+36,p))
       data.set(bytes.subarray(base+20,base+36),data.length-16)
       pending.push(crypto.subtle.decrypt({name:'AES-GCM',iv:bytes.subarray(base+8,base+20)},key,data)
        .then(()=>row,e=>{if(e.name!=='OperationError')throw e;return null}))
      }
      for(const row of await Promise.all(pending))if(row){compact.set(row,n);n+=row.length}
     }
     core.scan(compact.subarray(0,n))
    }
   }
  }
 }
 try{
 const result={scan:[],hash:[]}
 for(let i=0;i<4;i++){
  await new Promise(r=>setTimeout(r,0))
  const t=performance.now()
  await scan()
  const mid=performance.now()
  const out=await finish()
  const end=performance.now()
  result.scan.push(mid-t);result.hash.push(end-mid)
  const actual=hex(out)
  if(i&&actual!==result.hex)throw Error('inconsistent repeat')
  result.hex=actual
 }
 return result
 }finally{await close()}
}

