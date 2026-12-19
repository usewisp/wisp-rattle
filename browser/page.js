'use strict'
const statusLine = document.getElementById('status')
const bytes = async name => {
  const r = await fetch(name)
  if (!r.ok) throw Error(name)
  return new Uint8Array(await r.arrayBuffer())
}
const load = async name => (await WebAssembly.instantiate(await bytes(name + '.wasm'))).instance.exports
const offset = 4 << 20
async function lifted(name) {
  const e = await load(name)
  const mem = new Uint8Array(e.memory.buffer, e.ram())
  mem.set(await bytes(name + '.data'))
  return {e, mem:mem.subarray(offset, 2*offset)}
}
function decimal(a) {
  let n = 0n
  for (let i = a.length-1; i >= 0; i--) n = n*256n + BigInt(a[i])
  return n.toString()
}
function equal(actual, expected, label) {
  if (actual.length !== expected.length) throw Error(label+' length')
  for (let i=0; i<actual.length; i++) {
    if (actual[i] !== expected[i]) throw Error(label+' mismatch at '+i)
  }
}
function report(id, samples) {
  const median = {}
  let html = '<table><tr><th>Implementation</th><th>Median</th><th>Relative to rustc</th><th>Samples</th></tr>'
  for (const [label, a] of Object.entries(samples)) {
    median[label] = [...a].sort((x,y)=>x-y)[2]
    const relative = median[label]/median.rustc
    html += '<tr><td>'+label+'</td><td>'+median[label].toFixed(2)+'</td><td>'+relative.toFixed(2)+'×</td><td>'+a.map(n=>n.toFixed(2)).join(' · ')+'</td></tr>'
  }
  document.getElementById(id).innerHTML = html+'</table>'
  return {samples, median}
}

async function hashes() {
  const light = globalThis['@lightprotocol/hasher'].rs
  const hasher = await light.WasmFactory.getInstance()
  const rust = await load('rust-poseidon')
  const {e,mem} = await lifted('poseidon')
  const input = await bytes('notes')
  const native = await bytes('native-hashes')
  const n = input.length/128
  const raw = Array.from({length:n}, (_,i)=>input.subarray(i*128,i*128+128))
  const text = raw.map(row=>[0,32,64,96].map(pos=>decimal(row.subarray(pos,pos+32))))
  const rustIO = new Uint8Array(rust.memory.buffer,rust.buffer(),128)
  const wasm = (io,invoke) => {
    const result = io.subarray(0,32)
    return (out,count) => {
      for (let i=0; i<count; i++) {
        io.set(raw[i])
        invoke()
        out.set(result,i*32)
      }
    }
  }
  const engines = {
    rustc: wasm(rustIO,()=>{if (!rust.hash_raw(4)) throw Error('invalid note')}),
    Rattle: wasm(mem,()=>e.run(offset,128)),
    Light: (out,count)=>{for (let i=0; i<count; i++) out[i]=hasher.poseidonHashString(text[i])}
  }
  const expected = new Uint8Array(n*32)
  engines.rustc(expected,n)
  equal(native,expected,'native Rattle')
  const strings = raw.map((_,i)=>decimal(expected.subarray(i*32,i*32+32)))
  const samples = {rustc:[],Rattle:[],Light:[]}
  const order = Object.keys(samples)
  statusLine.textContent = 'Checking '+n+' notes per batch…'
  for (let round=-1; round<5; round++) {
    for (const label of order) {
      const out = label==='Light' ? new Array(n) : new Uint8Array(n*32)
      const run = engines[label]
      const start = performance.now()
      run(out,n)
      const elapsed = performance.now()-start
      equal(out,label==='Light'?strings:expected,label+' batch '+round)
      if (round>=0) samples[label].push(elapsed*1000/n)
    }
    order.push(order.shift())
  }
  return {n, simd:light.hasWasmSimd(), first:strings[0], last:strings[n-1], ...report('hash',samples)}
}

async function proofs() {
  const rust = await load('rust-groth16')
  const {e,mem} = await lifted('groth16')
  const data = await bytes('squares')
  const native = await bytes('native-proof')
  const n = new DataView(data.buffer).getUint32(0,true)
  const le = x => Uint8Array.from({length:32},(_,i)=>Number(x>>BigInt(8*i)&255n))
  const prime=21888242871839275222246405745257275088548364400416034343698204186575808495617n
  const slots = [data.slice(4,4+n),data.slice(4+n),le(123456789n),le(prime-987654321n)]
  slots.forEach((buf,i)=>{
    const pos=rust.reserve(i,buf.length)
    new Uint8Array(rust.memory.buffer,pos,buf.length).set(buf)
  })
  const decode = (ptr,len)=>JSON.parse(new TextDecoder().decode(new Uint8Array(rust.memory.buffer,ptr,len)))
  const samples = {rustc:[],Rattle:[]}
  let proof, signals
  for (let i=-1; i<5; i++) {
    statusLine.textContent = 'Checking synthetic proofs · '+(i<0?'warm-up':(i+1)+' of 5')
    let actual
    for (const label of i%2 ? ['Rattle','rustc'] : ['rustc','Rattle']) {
      if (label==='rustc') {
        const start = performance.now()
        const pos = rust.prove(0,1,2,3)
        const ms = performance.now()-start
        if (!pos) throw Error('rustc prove failed')
        if (i>=0) samples.rustc.push(ms)
        proof = decode(pos,rust.output_len())
        signals = decode(rust.public_ptr(),rust.public_len())
      } else {
        mem.set(data)
        const start = performance.now()
        e.run(offset,data.length)
        const ms = performance.now()-start
        if (i>=0) samples.Rattle.push(ms)
        actual = mem.slice(0,288)
      }
    }
    equal(actual,native,'native proof')
    const fields = Array.from({length:9},(_,j)=>decimal(actual.subarray(j*32,j*32+32)))
    const {pi_a:a,pi_b:b,pi_c:c} = proof
    equal([a[2],...b[2],c[2]],['1','1','0','1'],'projective coordinates')
    equal(fields,[...a.slice(0,2),...b[0],...b[1],...c.slice(0,2),...signals],'proof '+i)
    proof = {pi_a:[...fields.slice(0,2),'1'],pi_b:[fields.slice(2,4),fields.slice(4,6),['1','0']],pi_c:[...fields.slice(6,8),'1'],protocol:'groth16',curve:'bn128'}
    signals = fields.slice(8)
  }
  return {proof, signals, arenaBytes:Number(e.used())-(8<<20), ...report('proof',samples)}
}

window.finished = (async()=>{
  const hash = await hashes()
  const result = {hash}
  if (!location.search.includes('hash-only')) result.prover = await proofs()
  statusLine.textContent = 'All browser outputs matched rustc Wasm and native Rattle.'
  return result
})().catch(err=>{statusLine.textContent=String(err);throw err})
