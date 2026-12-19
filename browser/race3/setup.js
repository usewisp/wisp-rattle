'use strict'
// All binary files, including all phases of setup, live only in memory.
const prime = 21888242871839275222246405745257275088548364400416034343698204186575808495617n
function binary(magic, version, sizes, write) {
  const data = new Uint8Array(12 + sizes.reduce((sum, n) => sum + 12 + n, 0))
  const view = new DataView(data.buffer)
  let pos = 4
  data.set(new TextEncoder().encode(magic))
  function u32(n) { view.setUint32(pos,n,true); pos+=4 }
  function u64(n) { view.setBigUint64(pos,BigInt(n),true); pos+=8 }
  function field(x) { for(let i=0;i<4;i++,x>>=64n) u64(x) }
  u32(version)
  u32(sizes.length)
  sizes.forEach((n,i) => {
    u32(i+1)
    u64(n)
    const end = pos + n
    write(i+1,u32,u64,field)
    if(pos !== end) throw Error('Wrong section size in '+magic)
  })
  return data
}
function squares() {
  const n = 33862, rows = n-2
  const w = [1n]
  w[8] = 7n
  const r1cs = binary('r1cs',1,[64,120*rows,8*n],(id,u32,u64,field) => {
    if(id===1) {
      u32(32); field(prime); u32(n); u32(7); u32(0); u32(1); u64(n); u32(rows)
    } else if(id===2) {
      const term = i => { u32(1); u32(i); field(1n) }
      // Number the last seven squares 1..7 so they become public outputs.
      let i=8
      for(let j=0;j<rows;j++) {
        const next = j<rows-7 ? i+1 : j-rows+8
        w[next] = w[i]*w[i]%prime
        term(i); term(i); term(next)
        i=next
      }
    } else {
      for(let i=0;i<n;i++) u64(i)
    }
  })
  const witness = binary('wtns',2,[40,32*n],(id,u32,u64,field) => {
    if(id===1) { u32(32); field(prime); u32(n) }
    else for(const x of w) field(x)
  })
  return {r1cs,witness,signals:w.slice(1,8).map(String)}
}
async function fixture(progress=console.log) {
  const {curves,powersOfTau,zKey} = snarkjs
  const mem = () => ({type:'mem'})
  const init=mem(), beacon=mem(), ptau=mem(), z=mem()
  const {r1cs,witness,signals}=squares()
  const curve=await curves.getCurveFromName('bn128')
  try {
    progress('Preparing powers of tau')
    await powersOfTau.newAccumulator(curve,16,init)
    progress('Applying the public test beacon')
    await powersOfTau.beacon(init,beacon,'test','93'.repeat(32),10)
    progress('Preparing phase two')
    await powersOfTau.preparePhase2(beacon,ptau)
    progress('Building synthetic proving parameters')
    await zKey.newZKey(r1cs,ptau,z)
    const vk=await zKey.exportVerificationKey(z)
    if(vk.nPublic!==7) throw Error('Incorrect public signal count')
    progress('Ready')
    return {z:z.data,witness,signals,vk}
  } finally { await curve.terminate() }
}
