// In-process fetch transport. No sockets. The byte model counts the target,
// request body and serialized response body. All application calls are serial.
export function indexer(bytes, base, oracle, accounts, profile) {
  const log = [], offsets = [], n = oracle.count
  const view = new DataView(bytes.buffer,bytes.byteOffset,bytes.length)
  let p=0
  for(let i=base;i<n;i++){
    offsets.push(p)
    if(view.getUint32(p,true)!==i) throw Error('bad fixture index')
    p+=40+view.getUint32(p+4,true)
  }
  offsets.push(p)
  if(p!==bytes.length) throw Error('bad fixture length')
  const byHex = new Map(oracle.notes.map(x=>[x.encrypted,x.index]))
  const byCommitment = new Map(oracle.notes.map(x=>[x.commitment,x]))
  async function fetch(target,{body=''}={}){
    const {pathname:path,searchParams:q}=new URL(target,'https://offline.invalid')
    let data,from,to,items=0
    switch(path){
      case '/utxos/range':
      case '/outputs': {
        from=Number(q.get('start'))
        to=Math.min(n, Number(q.get('end'))+(path==='/outputs'?0:1))
        if(!(base<=from && from<=to)) throw Error('range out of bounds')
        if(path==='/outputs')data=bytes.subarray(offsets[from-base],offsets[to-base])
        else {
          const encrypted_outputs=[]
          for(let i=from-base;i<to-base;i++){
            const entry=bytes.subarray(offsets[i]+40,offsets[i+1])
            encrypted_outputs.push(entry.toHex?entry.toHex():entry.toString("hex"))
          }
          data={encrypted_outputs,total:n,hasMore:to<n}
        }
        break
      }
      case '/utxos/indices': {
        const values=JSON.parse(body).encrypted_outputs
        items=values.length
        data={indices:values.map(v=>byHex.get(v))}
        break
      }
      case '/merkle/proofv2/': {
        const values=q.get('commitments').split(',')
        items=values.length
        data={root:oracle.root,nextIndex:n,proofs:values.map(v=>{
          const {pathElements,pathIndices}=byCommitment.get(v)
          return {pathElements,pathIndices}
        })}
        break
      }
      case '/rpc': {
        const addresses=JSON.parse(body).params[0]
        items=addresses.length
        if(items>100||items%2)throw Error('bad PDA group')
        const value=addresses.map(a=>{
          if(!Object.hasOwn(accounts,a))throw Error('unexpected nullifier PDA')
          return accounts[a]
        })
        data={result:{value}}
        break
      }
      default: throw Error('unexpected request')
    }
    const output=data instanceof Uint8Array?data:JSON.stringify(data)
    const size=target.length+body.length+output.length
    log.push({path,from,to,items,bytes:size})
    if(profile)await new Promise(r=>setTimeout(r,profile.ms+size*.008/profile.mbps))
    return new Response(output)
  }
  return {fetch,log}
}
export function totals(log){
  const t={requests:log.length,bytes:0,identifying:0,indices:0,proofs:0,rpc:0,nullifiers:0,ranges:0}
  for(const x of log){
    t.bytes+=x.bytes
    if(x.path==='/rpc'){ t.rpc++; t.nullifiers+=x.items/2 }
    else if(x.path==='/utxos/indices'){ t.identifying++; t.indices++ }
    else if(x.path==='/merkle/proofv2/'){ t.identifying++; t.proofs++ }
    else t.ranges++
  }
  return t
}
