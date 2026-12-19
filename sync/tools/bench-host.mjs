import {indexer,totals} from './mock.mjs'

export async function run(input, sdk, sync){
  const {bytes,base,oracle,accounts,signature,snapshot,module,kind}=input
  const {PublicKey,PROGRAM_ID,Buffer}=sdk
  const {fetch,log}=indexer(bytes,base,oracle,accounts,input.profile)
  const readAccounts=async keys=>(await (await fetch('/rpc',{body:JSON.stringify({
    jsonrpc:'2.0',id:1,method:'getMultipleAccounts',params:[keys.map(String)]
  })})).json()).result.value
  let balanceTime,atBalance,result,saved
  const checkpoint=async x=>{saved=structuredClone(x)}
  const balance=()=>{balanceTime=performance.now()-start;atBalance=log.length}
  const start=performance.now()
  if(kind==='sdk'){
    const service=sdk.installNoteCodec(new sdk.EncryptionService())
    service.deriveEncryptionKeyFromSignature(Buffer.from(signature))
    const hasher=await sdk.WasmFactory.getInstance()
    let cursor=snapshot,state
    do{
      state=await sdk.recoverSdkNotes({service,hasher,cursor,checkpoint,readAccounts,
        fetchRange:async (a,b)=>(await fetch('/utxos/range?start='+a+'&end='+(b-1))).json(),
        resolveIndices:async values=>(await (await fetch('/utxos/indices',{
          body:JSON.stringify({encrypted_outputs:values}),method:'POST'
        })).json()).indices
      })
      cursor=state.cursor
    }while(!state.providerComplete)
    if(state.unsupportedOwnedNotes||cursor.offset!==oracle.count)throw Error('incomplete SOL recovery')
    balance()
    const open=cursor.notes.filter(x=>!x.spent)
    const {proofs,root,nextIndex}=await (await fetch('/merkle/proofv2/?commitments='+open.map(x=>x.commitment).join(','))).json()
    result={count:nextIndex,root,balances:{[sdk.NATIVE_MINT]:state.balanceLamports},
      notes:open.map(({index,commitment,amount},i)=>({index,commitment,amount,mint:sdk.NATIVE_MINT,...proofs[i]}))}
  }else{
    const isSpent=async nullifiers=>{
      const flags=[]
      for(let p=0;p<nullifiers.length;p+=50){
        const keys=[]
        for(const id of nullifiers.slice(p,p+50)){
          const be=Buffer.from(BigInt(id).toString(16).padStart(64,'0'),'hex')
          for(const seed of ['nullifier0','nullifier1'])
            keys.push(PublicKey.findProgramAddressSync([Buffer.from(seed),be],PROGRAM_ID)[0])
        }
        const rows=await readAccounts(keys)
        if(rows.length!==keys.length||rows.some(x=>x!==null&&x.owner!==String(PROGRAM_ID)))throw Error('bad RPC')
        for(let i=0;i<rows.length;i+=2)flags.push(rows[i]!==null||rows[i+1]!==null)
      }
      return flags
    }
    const head={pool:'fixture',root:oracle.root,count:oracle.count}
    result=await sync({signature,module,snapshot,checkpoint,isSpent,head:async()=>head,onBalance:balance,
      read:async(a,b)=>new Uint8Array(await (await fetch('/outputs?start='+a+'&end='+b)).arrayBuffer())})
    delete result.snapshot
  }
  const spendTime=performance.now()-start
  return {balanceTime,spendTime,...totals(log),atBalance,balanceBytes:totals(log.slice(0,atBalance)).bytes,
    log,result,saved}
}
