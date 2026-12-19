const fs=require('fs')
const {spawnSync}=require('child_process')
const fixture=require('../tools/fixture.cjs')
async function main(){
  const f=await fixture()
  try {
    const {input}=f
    const native=spawnSync('out/groth16',[],{input})
    console.log(input.length,native.status,native.stdout.length,native.stderr.toString())
    const e=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('out/groth16.wasm'))).exports
    const mem=new Uint8Array(e.memory.buffer,e.ram())
    mem.set(fs.readFileSync('out/groth16.data'))
    let off=4194304
    mem.set(input,off)
    try {
      console.time('prove')
      e.run(off,input.length)
      console.timeEnd('prove')
      require('node:assert/strict').deepEqual(Buffer.from(mem.slice(off,off+288)),native.stdout)
    } finally {console.log(e.used())}
  } finally {await f.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
