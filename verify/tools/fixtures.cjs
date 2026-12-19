// In-memory test ceremony adapted from ../rattle/tools/synthetic.cjs.
// The deterministic setup is unsuitable for any production use.
const os=require('node:os')
const cpus=os.cpus().slice(0,4)
os.cpus=()=>cpus
const {powersOfTau,zKey,groth16}=require('snarkjs')
const {buildBn128}=require('ffjavascript')
const {writeR1cs}=require('r1csfile')
const bin=require('@iden3/binfileutils')
const {randomBytes,randomInt}=require('node:crypto')
const fs=require('node:fs')
const assert=require('node:assert/strict')
const {pack}=require('./verify.mjs')
const mem=()=>({type:'mem'})
const q=21888242871839275222246405745257275088696311157297823662689037894645226208583n
const random=()=>BigInt('0x'+randomBytes(31).toString('hex'))+1n

async function prove(prime,z,witness){
  const w=mem()
  const fd=await bin.createBinFile(w,'wtns',2,2)
  await bin.startWriteSection(fd,1)
  await fd.writeULE32(32)
  await bin.writeBigInt(fd,prime,32)
  await fd.writeULE32(witness.length)
  await bin.endWriteSection(fd)
  await bin.startWriteSection(fd,2)
  for(const x of witness) await bin.writeBigInt(fd,x,32)
  await bin.endWriteSection(fd)
  await fd.close()
  const {proof,publicSignals:signals}=await groth16.prove(z,w)
  assert.deepEqual(signals,witness.slice(1,1+signals.length).map(String))
  return {proof,signals}
}

async function generate(){
  const curve=await buildBn128()
  const {Fr:F,r:prime}=curve
  const init=mem(),beacon=mem(),ptau=mem()
  await powersOfTau.newAccumulator(curve,10,init)
  await powersOfTau.beacon(init,beacon,'test','93'.repeat(32),10)
  await powersOfTau.preparePhase2(beacon,ptau)
  const groups=[]
  for(const n of [1,2,4]){
    const constraints=[]
    const term=i=>({[i]:F.one})
    if(n===1){
      for(let i=2;i<1002;i++) constraints.push([term(i),term(i),term(i===1001?1:i+1)])
    }else if(n===2) constraints.push([term(2),term(2),term(1)])
    else constraints.push([{...term(2),...term(3)},term(4),term(1)])
    function witness(x){
      if(n===2)return [1n,x*x%prime,x]
      if(n===4){const y=random(),t=random();return [1n,(x+y)*t%prime,x,y,t]}
      const w=[1n,0n,x]
      for(let i=2;i<1002;i++) w[i===1001?1:i+1]=w[i]**2n%prime
      return w
    }
    const w=witness(7n),nVars=w.length,circuit=mem(),z=mem()
    await writeR1cs(circuit,{F,prime,n8:32,nVars,nOutputs:1,nPubInputs:n-1,nPrvInputs:n===1?1:0,nLabels:nVars,constraints,map:w.map((_,i)=>i)})
    await zKey.newZKey(circuit,ptau,z)
    const vk=await zKey.exportVerificationKey(z)
    groups.push({vk,...await prove(prime,z,w),fresh:()=>prove(prime,z,witness(random()))})
  }
  const live=name=>JSON.parse(fs.readFileSync('../groth16/run/'+name+'.json'))
  groups.push({vk:live('verification_key'),signals:live('public'),proof:live('proof')})
  return {groups,prime}
}

const coords=[['pi_a',0],['pi_a',1],['pi_b',0,0],['pi_b',0,1],['pi_b',1,0],['pi_b',1,1],['pi_c',0],['pi_c',1]]
function change(proof,[name,i,j],delta){
  const p=structuredClone(proof)
  const a=j===undefined?p[name]:p[name][i], k=j??i
  a[k]=String((BigInt(a[k])+delta)%q)
  return p
}
async function cases(groups,prime,pairs){
  for(const g of groups){
    const {vk,signals:s,proof:p}=g
    g.cases=[]
    async function add(s,p,expected){
      const got=await groth16.verify(vk,s,p)
      assert.equal(got,expected)
      const [key,signals,proof]=pack(vk,s,p)
      g.key=key
      g.cases.push({signals,proof,expected})
    }
    await add(s,p,true)
    for(const c of coords) await add(s,change(p,c,1n),false)
    for(let i=0;i<s.length;i++){
      const t=s.slice()
      t[i]=String((BigInt(s[i])+1n)%prime)
      await add(t,p,false)
    }
    await add(s,{...p,pi_a:p.pi_c,pi_c:p.pi_a},false)
    await add(s,{...p,pi_a:[p.pi_a[0],String(q-BigInt(p.pi_a[1])),p.pi_a[2]]},false)
    for(const h of groups) if(h!==g) await add(s,h.proof,false)
    for(const name of ['pi_a','pi_b','pi_c']){
      const bad=structuredClone(p)
      bad[name][2]=name==='pi_b'?['1','1']:'0'
      assert.throws(()=>pack(vk,s,bad))
    }
    assert.throws(()=>pack(vk,s.slice(1),p))
    assert.throws(()=>pack({...vk,IC:vk.IC.slice(1)},s,p))
    assert.throws(()=>pack(vk,s,{...p,pi_a:[String(1n<<256n),'2','1']}))
    if(g.fresh)for(let i=0;i<pairs;i++){
      const {signals,proof}=await g.fresh()
      await add(signals,proof,true)
      if(randomInt(2)){
        const t=signals.slice(),j=randomInt(t.length)
        t[j]=String((BigInt(t[j])+random())%prime)
        await add(t,proof,false)
      }else await add(signals,change(proof,coords[randomInt(8)],random()),false)
    }
    console.log(s.length,'signals,',g.cases.length,'reference verdicts')
  }
}
module.exports={generate,cases}
