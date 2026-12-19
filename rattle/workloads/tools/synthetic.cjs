// Public test circuit only. This setup is reproducible and unsuitable for real proofs.
const os = require('node:os')
const cpus = os.cpus().slice(0, 4)
os.cpus = () => cpus
const {createRequire} = require('node:module')
const load = createRequire(require('node:path').resolve('../groth16/tools/verify.mjs'))
const {powersOfTau, zKey, groth16} = load('snarkjs')
const {buildBn128} = load('ffjavascript')
const {writeR1cs} = load('r1csfile')
const bin = load('@iden3/binfileutils')
const {spawnSync,execFileSync} = require('node:child_process')
const fs = require('node:fs')
const assert = require('node:assert/strict')
const mode = process.argv[2] || 'dev'
const mem = () => ({type:'mem'})
async function run() {
  const curve = await buildBn128()
  const {Fr:F,r:prime} = curve
  const init=mem(), beacon=mem(), ptau=mem(), circuit=mem(), z=mem()
  await powersOfTau.newAccumulator(curve,10,init)
  await powersOfTau.beacon(init,beacon,'test','93'.repeat(32),10)
  await powersOfTau.preparePhase2(beacon,ptau)
  const constraints=[], witness=[1n,0n,7n]
  const term = i => ({[i]: F.one})
  for(let i=2;i<1002;i++) {
    const next = i===1001 ? 1 : i+1
    witness[next]=witness[i]**2n % prime
    constraints.push([term(i),term(i),term(next)])
  }
  const nVars=witness.length
  await writeR1cs(circuit,{F,prime,n8:32,nVars,nOutputs:1,nPubInputs:0,nPrvInputs:1,nLabels:nVars,constraints,map:witness.map((_,i)=>i)})
  await zKey.newZKey(circuit,ptau,z)
  const vk=await zKey.exportVerificationKey(z)
  const w='out/squares.wtns'
  const fd=await bin.createBinFile(w,'wtns',2,2)
  await bin.startWriteSection(fd,1)
  await fd.writeULE32(32)
  await bin.writeBigInt(fd,prime,32)
  await fd.writeULE32(nVars)
  await bin.endWriteSection(fd)
  await bin.startWriteSection(fd,2)
  for(const x of witness) await bin.writeBigInt(fd,x,32)
  await bin.endWriteSection(fd)
  await fd.close()
  const prove=(exe,n,r,s)=>{
    const path='out/squares-public.json'
    const result=spawnSync('bash',['-o','pipefail','-c','cat | "$@"','run',exe,'/dev/stdin',w,n,r,s,path],{input:z.data})
    if(result.status!==0) throw Error(exe+' '+result.status+' '+result.stderr)
    const ms=Number(result.stderr)/1e6
    assert(Number.isFinite(ms) && ms>0)
    return {ms,proof:result.stdout.toString(),signals:fs.readFileSync(path,'utf8')}
  }
  const fixed=(exe,n)=>prove(exe,n,123456789,987654321)
  const ref=fixed('groth16/target/release/wisp_groth16',1)
  assert.deepEqual(JSON.parse(ref.signals),[String(witness[1])])
  assert(await groth16.verify(vk,JSON.parse(ref.signals),JSON.parse(ref.proof)))
  for(const program of process.argv.slice(3)) {
    for(const n of [1,4]) {
      const exes = [[program+'/target/release/wisp_groth16','rustc release'],['out/'+program+'-'+mode,'rattle stage2 '+mode]]
      for(const [exe,compiler] of exes) {
        if(mode==='O3' && compiler==='rustc release') continue
        const samples_ms=[]
        for(let i=0;i<5;i++){
          const p=fixed(exe,n)
          assert.equal(p.proof,ref.proof)
          assert.equal(p.signals,ref.signals)
          samples_ms.push(p.ms)
        }
        const other=prove(exe,n,424242,777777)
        assert.notEqual(other.proof,ref.proof)
        assert.equal(other.signals,ref.signals)
        assert(await groth16.verify(vk,JSON.parse(other.signals),JSON.parse(other.proof)))
        const prefix='measurements/squares-'+program+'-'+n+'-'+compiler.split(' ').pop()
        const data={program:program+' 1000 squares '+n+'T',compiler,check:'proof and public JSON byte-identical, second proof verified',samples_ms}
        fs.writeFileSync(prefix+'.samples.json',JSON.stringify(data,null,2)+'\n')
        fs.writeFileSync(prefix+'.json',JSON.stringify({ref,other,verified:true})+'\n')
        console.log(data)
        execFileSync('python3',['tools/summary.py'])
      }
    }
  }
}
run().catch(e=>{console.error(e);process.exitCode=1}).finally(async()=>{await globalThis.curve_bn128?.terminate()})
