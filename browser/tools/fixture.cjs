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
const mem = () => ({type:'mem'})
module.exports = async function fixture() {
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
  const w=mem()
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
  const header = Buffer.alloc(4)
  header.writeUInt32LE(z.data.length)
  return {
    input: Buffer.concat([header,z.data,w.data]),
    signal: String(witness[1]),
    verify: (signals,proof) => groth16.verify(vk,signals,proof),
    close: async () => {
      await curve.terminate()
      await globalThis.curve_bn128?.terminate()
    }
  }
}
