// snarkjs affine JSON -> little-endian bytes. Rust checks field bounds.
function check(ok) {
  if (!ok) throw new TypeError("invalid Groth16 input")
}
function array(xs,n) {
  check(Array.isArray(xs) && xs.length===n)
  for(let i=0;i<n;i++) check(Object.hasOwn(xs,i))
  return xs
}
function word(x) {
  check(typeof x==='bigint' || (typeof x==='string' && /^(0|[1-9][0-9]{0,77})$/.test(x)))
  let n=BigInt(x)
  check(n>=0n && n<1n<<256n)
  const out=new Uint8Array(32)
  for(let i=0;i<32;i++){out[i]=Number(n&255n);n>>=8n}
  return out
}
function concat(parts){
  const out=new Uint8Array(parts.reduce((n,p)=>n+p.length,0))
  let i=0
  for(const p of parts){out.set(p,i);i+=p.length}
  return out
}
function g1(p) {
  const [x,y,z]=array(p,3)
  check(z==='1'||z===1n)
  return concat([word(x),word(y)])
}
function g2(p) {
  const [x,y,z]=array(p,3)
  array(z,2)
  check((z[0]==='1'||z[0]===1n)&&(z[1]==='0'||z[1]===0n))
  return concat([...array(x,2),...array(y,2)].map(word))
}
function tags(x){check(x.protocol==='groth16' && x.curve==='bn128')}

function keyBytes(vk) {
  tags(vk)
  const n=vk.nPublic
  check(Number.isInteger(n) && n>=0 && n<=0xffffffff)
  const count=new Uint8Array(4)
  new DataView(count.buffer).setUint32(0,n,true)
  return concat([count,g1(vk.vk_alpha_1),g2(vk.vk_beta_2),g2(vk.vk_gamma_2),
    g2(vk.vk_delta_2),...array(vk.IC,n+1).map(g1)])
}
function statement(n,signals,proof) {
  tags(proof)
  return [
    concat(array(signals,n).map(word)),
    concat([g1(proof.pi_a),g2(proof.pi_b),g1(proof.pi_c)])
  ]
}

export function pack(vk,signals,proof) {
  return [keyBytes(vk),...statement(vk.nPublic,signals,proof)]
}

// Pass raw Wasm bytes and a trusted snarkjs verification key.
// A malformed key throws at initialization. Malformed proofs return false.
export async function createVerifier(wasmBytes,vk,{prepared=true}={}) {
  const key=keyBytes(vk)
  const count=vk.nPublic
  const {instance:{exports:e}}=await WebAssembly.instantiate(wasmBytes)
  function put(index,bytes) {
    const ptr=e.reserve(index,bytes.length)
    new Uint8Array(e.memory.buffer,ptr,bytes.length).set(bytes)
  }
  put(0,key)
  check(e.parse())
  if(prepared)check(e.prepare())
  return function verify(signals,proof) {
    let input
    try {input=statement(count,signals,proof)}
    catch (error) {
      if(error instanceof TypeError)return false
      throw error
    }
    put(1,input[0])
    put(2,input[1])
    return !!(prepared?e.check_prepared():e.check())
  }
}
