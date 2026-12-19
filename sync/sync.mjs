// Node 24 or a secure browser context. Supply a compiled local WebAssembly.Module.
const capacity = 2 ** 26
const encoder = new TextEncoder()

// Self-contained for classic blob workers. Reacquire views after WASM growth.
function instance(module) {
  const api = new WebAssembly.Instance(module).exports
  function view(len) {
    const ptr = api.buffer(len)
    return new Uint8Array(api.memory.buffer, ptr, len)
  }
  return (op, input, from, to) => {
    if (input) view(input.length).set(input)
    const size = api.run(op, from, to)
    if (size < 0) throw Error(['invalid frame', 'wrong position', 'invalid owned note',
      'commitment or path mismatch', 'duplicate commitment'][-size - 1])
    if (op !== 0 && op !== 2) return view(size).slice()
  }
}

async function workers(module, signature) {
  const node = !!globalThis.process?.versions?.node
  const WorkerClass = node ? (await import('node:worker_threads')).Worker : Worker
  const setup = node
    ? "const port=require('node:worker_threads').parentPort;const send=x=>port.postMessage(x);const listen=f=>port.on('message',f);"
    : "const send=x=>postMessage(x);const listen=f=>onmessage=e=>f(e.data);"
  const code = setup + `
    let run
    listen(m => {
      try {
        if (!run) {
          run = (${instance})(m.module)
          run(0, m.signature)
          send({})
        } else {
          send({value:run(1,m.bytes,m.from,m.to)})
        }
      } catch (e) { send({error:e.message}) }
    })`
  const url = node ? null : URL.createObjectURL(new Blob([code], {type:'text/javascript'}))
  const group = []
  const close = async () => {
    if (url) URL.revokeObjectURL(url)
    await Promise.all(group.map(w => w.terminate()))
  }
  function ask(w, message, transfer = []) {
    return new Promise((resolve, reject) => {
      const done = m => m.error ? reject(Error(m.error)) : resolve(m.value)
      if (node) {
        w.once('error', reject)
        w.once('message', m => { w.off('error', reject); done(m) })
      } else {
        w.onmessage = e => done(e.data)
        w.onerror = e => reject(Error(e.message))
      }
      w.postMessage(message, transfer)
    })
  }
  try {
    for (let i = 0; i < 4; i++) group.push(node ? new WorkerClass(code, {eval:true}) : new WorkerClass(url))
    await Promise.all(group.map(w => ask(w, {module, signature})))
  } catch (e) {
    await close()
    throw e
  }
  return {close, async scan(input, from, to) {
    if (!(input instanceof Uint8Array)) throw Error('expected range bytes')
    const bytes = new Uint8Array(input.buffer, input.byteOffset, input.byteLength)
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)
    let p = 0
    const parts = group.map((_, i) => {
      const a = from + Math.floor((to-from)*i/4)
      const b = from + Math.floor((to-from)*(i+1)/4)
      const start = p
      for (let j=a; j<b; j++) {
        if (p+40 > bytes.length) throw Error('short range')
        if (view.getUint32(p,true) !== j) throw Error('reordered range')
        p += 40 + view.getUint32(p+4,true)
      }
      if (p > bytes.length) throw Error('short range')
      return {from:a,to:b,bytes:bytes.slice(start,p)}
    })
    if (p !== bytes.length) throw Error('extra range bytes')
    return Promise.all(parts.map(async (m,i) => ({
      end:m.to, fragment:await ask(group[i],m,[m.bytes.buffer])
    })))
  }}
}

function address(bytes) {
  let n=0n, zeros=0, result=''
  for (const b of bytes) {
    if (!n && !b) zeros++
    n=n*256n+BigInt(b)
  }
  while(n){
    result='123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz'[Number(n%58n)]+result
    n/=58n
  }
  return '1'.repeat(zeros)+result
}

function decode(bytes) {
  const view = new DataView(bytes.buffer,bytes.byteOffset,bytes.length)
  const number = p => {
    let x=0n
    for(let i=p+31;i>=p;i--) x=x*256n+BigInt(bytes[i])
    return String(x)
  }
  const notes=[]
  for(let p=32;p<bytes.length;p+=981){
    const index=view.getUint32(p,true)
    notes.push({index,version:bytes[p+4],amount:String(view.getBigUint64(p+13,true)),
      blinding:number(p+21),mint:address(bytes.subarray(p+53,p+85)),
      commitment:number(p+85),nullifier:number(p+117),
      pathElements:Array.from({length:26},(_,h)=>number(p+149+h*32)),
      pathIndices:Array.from({length:26},(_,h)=>(index>>>h)&1)})
  }
  return {root:number(0),notes}
}

// Version, pool and public cursor are associated data. Each save gets a fresh IV.
async function storage(signature,pool) {
  const subtle=globalThis.crypto.subtle
  const material=await subtle.importKey('raw',signature,'HKDF',false,['deriveKey'])
  const key=await subtle.deriveKey({name:'HKDF',hash:'SHA-256',salt:new Uint8Array(32),
    info:encoder.encode('wisp/local-sync/v1')},material,{name:'AES-GCM',length:256},false,['encrypt','decrypt'])
  function params(iv,count){
    return {name:'AES-GCM',iv,additionalData:encoder.encode(JSON.stringify([1,pool,count]))}
  }
  return {
    async save(count,data){
      const iv=globalThis.crypto.getRandomValues(new Uint8Array(12))
      const sealed=await subtle.encrypt(params(iv,count),key,data)
      return {v:1,pool,count,iv:[...iv],data:[...new Uint8Array(sealed)]}
    },
    async open(s){
      if(s.v!==1||s.pool!==pool)throw Error('snapshot version or pool mismatch')
      try{
        return new Uint8Array(await subtle.decrypt(params(Uint8Array.from(s.iv),s.count),key,Uint8Array.from(s.data)))
      }catch{throw Error('snapshot authentication failed')}
    }
  }
}

function checkHead(h, pool, min) {
  if (typeof h.pool!=='string'||!h.pool||h.pool!==pool||typeof h.root!=='string'||
      !Number.isSafeInteger(h.count)||h.count<min||h.count>capacity) throw Error('invalid or regressed pool head')
  return {...h}
}

/** head returns a trusted {pool,count,root}. read uses exclusive end.
 * checkpoint must replace the last snapshot atomically. isSpent must return
 * ordered Booleans. All amounts, fields and nullifiers are decimal strings.
 */
export async function sync({module, signature, head, read, isSpent, snapshot,
  checkpoint=async()=>{}, onBalance=()=>{}, batch=32768}) {
  if(!(signature instanceof Uint8Array)||signature.length!==64)throw Error('64-byte signature required')
  if(!Number.isInteger(batch)||batch<1||batch>65536)throw Error('invalid batch')
  signature=Uint8Array.from(signature)
  let cursor=snapshot?.count??0
  if(!Number.isSafeInteger(cursor)||cursor<0)throw Error('bad cursor')
  const initial=await head()
  let tip=checkHead(initial,initial.pool,cursor)
  const cache=await storage(signature,tip.pool)
  const main=instance(module)
  if(snapshot)main(2,await cache.open(snapshot),0,cursor)
  let team
  try{
    for(let attempt=0;attempt<8;attempt++){
      while(cursor<tip.count){
        const to=Math.min(cursor+batch,tip.count)
        team??=await workers(module,signature)
        const parts=await team.scan(await read(cursor,to),cursor,to)
        for(const {end,fragment} of parts)main(2,fragment,0,end)
        cursor=to
        if(cursor<tip.count)await checkpoint(await cache.save(cursor,main(3)))
      }
      const state=decode(main(4))
      if(state.root!==tip.root)throw Error('pool root mismatch, discard cached prefix and rebuild')
      const saved=await cache.save(cursor,main(3))
      await checkpoint(structuredClone(saved))
      const ids=state.notes.map(o=>o.nullifier)
      const flags=ids.length?await isSpent(ids.slice()):[]
      if(!Array.isArray(flags)||flags.length!==ids.length)throw Error('invalid spent evidence')
      const balances={},notes=[]
      for(const [i,note] of state.notes.entries()){
        if(typeof flags[i]!=='boolean')throw Error('invalid spent flag')
        balances[note.mint]??='0'
        if(!flags[i]){
          notes.push(note)
          balances[note.mint]=String(BigInt(balances[note.mint])+BigInt(note.amount))
        }
      }
      tip=checkHead(await head(),tip.pool,cursor)
      if(tip.count!==cursor)continue
      if(tip.root!==state.root)throw Error('pool changed at fixed count')
      onBalance({...balances})
      return {root:state.root,count:cursor,notes,balances,snapshot:saved}
    }
    throw Error('pool keeps growing, retry from last checkpoint')
  }finally{await team?.close()}
}
