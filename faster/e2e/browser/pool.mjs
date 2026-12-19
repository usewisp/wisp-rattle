import {Prover} from './prover.mjs';

const prime = 21888242871839275222246405745257275088548364400416034343698204186575808495617n;

function bigEndian(bytes) {
  return bytes.reduce((n, b) => (n << 8n) + BigInt(b), 0n);
}

function blinder() {
  for (;;) {
    const bytes = crypto.getRandomValues(new Uint8Array(32));
    bytes[0] &= 63;
    if (bigEndian(bytes) < prime) return bytes.reverse();
  }
}


// The same module runs in dedicated workers. Only the page loads snarkjs.
function workerMain() {
  let p;
  const actions = {
    async init({module, source, index, partitions, plan, layout, cached}) {
      p = new Prover(module);
      const z = source instanceof Blob ? new Uint8Array(await source.arrayBuffer()) : source;
      p.put(0,z);
      if (!p.api.load_part(index,partitions,plan)) throw Error('Invalid zkey');
      if (cached) p.put(7,cached);
      if (layout>1 && !p.api.tables(layout,!!cached)) throw Error('Invalid table');
      if (cached) p.api.reserve(7,0);
    },
    split({stage,index,bytes}){
      if(bytes)p.put(7,bytes);
      return p.read(p.api.split_coset(stage,index));
    },
    memory:()=>p.api.memory.buffer.byteLength,
    witness(w) {
      p.put(1,w);
      if (!p.api.set_witness()) throw Error('Invalid witness');
    },
    stripe({table,index,stripes,h}) {
      if (h) p.put(4,h);
      return p.read(p.api.stripe(table,index,stripes)).subarray(1);
    },
    part(h) {
      p.put(4,h);
      return p.read(p.api.part());
    },
    compute: ({r, s}) => p.compute(r, s),
    coset: i => p.read(p.api.coset(i)),
    makeH(abc) {
      abc.forEach((v, i) => p.put(4 + i, v));
      return p.read(p.api.make_h());
    },
    finish({r, s, records,merge,h}) {
      if(h)p.put(4,h);
      p.put(2, r);
      p.put(3, s);
      p.put(5, records);
      return p.result(merge?p.api.merge():p.api.finish());
    },
  };
  self.onmessage = async ({data: {name, data}}) => {
    try {
      const result = await actions[name](data);
      // Prover.read returns a slice, so transferring never detaches WASM memory.
      const buffers = result instanceof Uint8Array ? [result.buffer]
        : result?.proof ? [result.proof.buffer, result.publicSignals.buffer] : [];
      self.postMessage({result}, buffers);
    } catch (error) {
      self.postMessage({error: error.message});
    }
  };
}

function workerClient(id) {
  const worker = new Worker(import.meta.url, {type: 'module', name: 'prover-' + id});
  let pending, failure;
  worker.onerror = event => {
    failure = Error(event.message || 'Could not start prover worker ' + id);
    pending?.reject(failure);
  };
  worker.onmessage = ({data: {result, error}}) => {
    if (error) pending.reject(Error(error));
    else pending.resolve(result);
    pending = null;
  };
  const call = (name, data, transfer = []) => new Promise((resolve, reject) => {
    if (failure) throw failure;
    if (pending) throw Error('Concurrent calls to worker ' + id);
    pending = {resolve, reject};
    worker.postMessage({name, data}, transfer);
  });
  call.close = () => worker.terminate();
  return call;
}

// One outer DIF layer, six independent half-transforms, then
// one outer DIT layer. Each intermediate buffer changes owners.
async function halves(workers,abc) {
  const jobs=[];
  const out=[[],[],[]];
  await Promise.all(abc.map(async (_,index)=>{
    const bytes=await workers[index%workers.length]('split',{stage:0,index});
    for(let k=0;k<2;k++){
      const half=bytes.length/2;
      jobs.push({index,k,bytes:bytes.slice(k*half,(k+1)*half)});
    }
  }));
  await Promise.all(workers.map(async call=>{
    while(jobs.length){
      const {index,k,bytes}=jobs.shift();
      out[index][k]=await call('split',{stage:1,bytes},[bytes.buffer]);
    }
  }));
  await Promise.all(out.map(async ([a,b],index)=>{
    const bytes=new Uint8Array(a.length+b.length);
    bytes.set(a);bytes.set(b,a.length);
    abc[index]=await workers[index]('split',{stage:2,bytes},[bytes.buffer]);
  }));
}

async function schedule(workers, r, s, t, small, share, split) {
  const first = workers[0];
  if (workers.length === 1) return first('compute', {r, s});
  const stripes = [12, 12, 8, 5, 4];
  const parts = stripes.map(n => Array(n));
  const queue = [];
  function enqueue(table) {
    for (let index = 0; index < stripes[table]; index++) {
      queue.push({table, index, stripes: stripes[table]});
    }
  }
  for (const table of [1, 2, 3, 4]) enqueue(table);
  const start = performance.now();
  const abc = [null,null,null];
  if(split)await halves(workers,abc);
  const transforms = workers.map(async (call, id) => {
    if(split)return;
    for (let i = id; i < 3; i += workers.length) abc[i] = await call('coset', i);
  });
  const ready = Promise.all(transforms).then(async () => {
    const h = await first('makeH', abc, abc.map(v => v.buffer));
    t.hReady = performance.now() - start;
    // Prioritize H ahead of the remaining short jobs.
    const tail = queue.splice(0);
    enqueue(0);
    queue.push(...tail);
    return share(h);
  });
  if(small){
    const h=await ready;
    const votes=await Promise.all(workers.map(call=>call('part',h)));
    const records=new Uint8Array(votes.length*5*193);
    votes.forEach((v,i)=>records.set(v,i*5*193));
    return first('finish',{r,s,records,merge:true},[records.buffer]);
  }
  let firstHasH=false;
  await Promise.all(workers.map(async (call, id) => {
    await transforms[id];
    if (!id) await ready;
    let hasH = false;
    for (;;) {
      if (!queue.length) await ready;
      const job = queue.shift();
      if (!job) return;
      if (job.table === 0 && !hasH) {
        job.h = await ready;
        hasH = true;
        if(!id)firstHasH=true;
      }
      parts[job.table][job.index] = await call('stripe', job);
    }
  }));
  const size = 193;
  const records = new Uint8Array(parts.flat().reduce((a,b) => a+b.length, 0));
  let offset = 0;
  for (const group of parts) {
    group.forEach((v, id) => {
      for (let j = 0; j < v.length; j += size) {
        records.set(v.subarray(j, j+size), offset + id*size + j*group.length);
      }
    });
    offset += group.reduce((a,b) => a+b.length, 0);
  }
  return first('finish', {r, s, records,h:firstHasH?null:await ready}, [r.buffer, s.buffer, records.buffer]);
}


if(typeof window==='undefined') workerMain();

// Keep the common header, public points and sparse coefficients.
// Split each point array independently at a whole-point boundary.
function part(z, i, n) {
  const d=new DataView(z.buffer,z.byteOffset,z.length);
  const parts=[z.subarray(0,12)];
  let offset=12;
  for(let j=0;j<d.getUint32(8,true);j++){
    const id=d.getUint32(offset,true);
    const size=Number(d.getBigUint64(offset+4,true));
    if(size>z.length-offset-12)throw Error('Truncated section');
    const header=z.slice(offset,offset+12);
    offset+=12;
    let body=z.subarray(offset,offset+size);
    if(id>=5&&id<=9){
      const width=id===7?128:64;
      const len=size/width;
      if(!Number.isInteger(len))throw Error('Invalid point section');
      const pos=k=>width*(Math.floor(len/n)*k+Math.min(k,len%n));
      body=body.subarray(pos(i),pos(i+1));
      new DataView(header.buffer).setBigUint64(4,BigInt(body.length),true);
    }
    parts.push(header,body);
    offset+=size;
  }
  if(offset!==z.length)throw Error('Trailing bytes');
  return new Blob(parts);
}

// One pool per trusted circuit. The caller must serialize proofs.
// The optional cache is tied to the exact zkey and layout.
export async function pool(module,zkey,count,{small=false,shared=false,split=false,layout=1,cache}={}){
  if(![1,2,4,8].includes(count))throw Error('Invalid worker count');
  if(split&&(small||count<4))throw Error("Split needs four or more full workers");
  if(shared&&!crossOriginIsolated)throw Error('Isolation required');
  if(small&&cache)throw Error('Use per-part precomputation in small mode');
  const workers=Array.from({length:count},(_,i)=>workerClient(i));
  const close=()=>workers.forEach(w=>w.close());
  const share=v=>{
    if(!shared)return v;
    const b=new Uint8Array(new SharedArrayBuffer(v.length));
    b.set(v);
    return b;
  };
  const partitions=small?count:1;
  const common=partitions>1?null:shared?share(zkey):new Blob([zkey]);
  const cached=cache?share(cache):null;
  try {
    await Promise.all(workers.map((call,i)=>call('init',{
      module,source:common??part(zkey,i,count),index:small?i:0,
      partitions,plan:i<3&&!small,layout,cached,
    })));
  } catch(e){close();throw e}
  let active=false;
  const run=async (t,w,blinders)=>{
    if(active)throw Error('Concurrent proofs');
    active=true;
    try{
      const start=performance.now();
      const wtns=share(w);
      await Promise.all(workers.map(call=>call('witness',wtns)));
      t.parse=performance.now()-start;
      const [r,s]=blinders??[blinder(),blinder()];
      return await schedule(workers,r,s,t,small,share,split);
    } finally {active=false}
  };
  run.close=close;
  run.memory=()=>Promise.all(workers.map(call=>call('memory')));
  return run;
}
