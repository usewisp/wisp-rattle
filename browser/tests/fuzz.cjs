const fs = require('node:fs')
const {execFileSync} = require('node:child_process')
const {createHash} = require('node:crypto')
const assert = require('node:assert/strict')
const {buildBn128} = require('ffjavascript')
const read=fs.readFileSync
const sha=b=>createHash('sha256').update(b).digest('hex')
async function test(){
  const curve=await buildBn128(true)
  const seed='staged differential v1'
  const variants=process.argv.length>2 ? process.argv.slice(2) : ['staged']
  const images=variants.map(name=>{
    const bytes=read('out/'+name+'.wasm')
    const module=new WebAssembly.Module(bytes)
    assert.deepEqual(WebAssembly.Module.imports(module),[])
    const api=new WebAssembly.Instance(module).exports
    const ram=new Uint8Array(api.memory.buffer,api.ram())
    ram.set(read('out/staged.data'))
    return {name,digest:sha(bytes),api,ram}
  })
  const outputs=createHash('sha256')
  const counts=Array.from({length:4},()=>[0,0,0,0])
  const n=10000, batches=5, offset=4<<20
  for(let batch=0;batch<batches;batch++){
    const input=Buffer.alloc(1+128+n*352)
    let pos=1
    function write(x){
      for(let j=0;j<4;j++,x>>=64n){
        input.writeBigUInt64LE(BigInt.asUintN(64,x),pos)
        pos+=8
      }
    }
    for(const x of curve.G2.toObject(curve.G2.g).slice(0,2).flat()) write(x)
    const random=createHash('shake256',{outputLength:n*68}).update(seed+' '+batch).digest()
    for(let i=0;i<n;i++){
      pos=129+i*352
      for(let j=0;j<2;j++){
        const off=68*i+32*j
        let x=BigInt('0x'+random.toString('hex',off,off+32))%curve.r
        if(i<9) x=[0n,1n,curve.r-1n][j ? i%3 : Math.floor(i/3)]
        write(x)
      }
      for(let j=0;j<4;j++){
        const k=random[i*68+64+j]&3
        counts[j][k]++
        input[pos++]=k
      }
    }
    const oracle=execFileSync('out/staged',{input,maxBuffer:input.length})
    assert.equal(oracle.length,input.length-1)
    outputs.update(oracle)
    for(const {name,api,ram} of images){
      ram.set(input.subarray(1),offset)
      api.fuzz(offset,oracle.length)
      const actual=ram.subarray(offset,offset+oracle.length)
      const diff=oracle.findIndex((b,i)=>b!==actual[i])
      assert.equal(diff,-1,name+' batch '+batch+' byte '+diff)
    }
  }
  await curve.terminate()
  const report={seed,batches,rows:n*batches,operations:n*batches*4,counts,
    elf:sha(read('out/staged')),wasm:Object.fromEntries(images.map(v=>[v.name,v.digest])),
    nativeOutput:outputs.digest('hex'),matched:true}
  fs.writeFileSync('out/fuzz.json',JSON.stringify(report,null,2)+'\n')
  console.log(JSON.stringify(report))
}
test().catch(e=>{console.error(e); process.exitCode=1})
