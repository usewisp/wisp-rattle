import {Worker, parentPort, workerData, isMainThread} from 'node:worker_threads';
import {Prover} from '../wasm/prover.mjs';

function shared(bytes) {
  const view=new Uint8Array(new SharedArrayBuffer(bytes.length));
  view.set(bytes);
  return view;
}

if(!isMainThread) {
  const {module,z,w,id,count}=workerData;
  const p=new Prover(module);
  p.put(0,z);
  p.put(1,w);
  const actions={
    prepare:()=>p.prepare(),
    coset:i=>p.read(p.api.coset(i)),
    makeH:abc=>{
      abc.forEach((v,i)=>p.put(4+i,v));
      return shared(p.read(p.api.make_h()));
    },
    windows:h=>{
      p.put(4,h);
      return p.read(p.api.windows(id,count));
    },
    finish:({r,s,records})=>{
      p.put(2,r); p.put(3,s); p.put(5,records);
      return p.result(p.api.finish());
    }
  };
  parentPort.on('message',({name,data})=>parentPort.postMessage(actions[name](data)));
}

// One in-flight message per worker. Each instance owns its allocator and stack.
export function pool(module,key,witness,count) {
  if(!Number.isInteger(count)||count<2||count>8) throw Error('expected 2 to 8 workers');
  const z=shared(key),w=shared(witness);
  const workers=Array.from({length:count},(_,id)=>new Worker(new URL(import.meta.url),{
    workerData:{module,z,w,id,count}
  }));
  function call(id,name,data) {
    return new Promise((resolve,reject)=>{
      const worker=workers[id];
      function fail(err){worker.off('message',done);reject(err);}
      function done(result){worker.off('error',fail);resolve(result);}
      worker.once('message',done);
      worker.once('error',fail);
      worker.postMessage({name,data});
    });
  }
  const all=(name,data)=>Promise.all(workers.map((_,i)=>call(i,name,data)));
  return {
    prepare:()=>all('prepare'),
    async compute(r,s) {
      const abc=[];
      await Promise.all(workers.map(async (_,id)=>{
        for(let i=id;i<3;i+=count) abc[i]=await call(id,'coset',i);
      }));
      const parts=await all('windows',await call(0,'makeH',abc));
      const size=193;
      const records=new Uint8Array(parts.reduce((sum,v)=>sum+v.length,0));
      for(let i=0;i<parts.length;i++) {
        const v=parts[i];
        for(let j=0;j<v.length;j+=size) records.set(v.subarray(j,j+size),size*i+j*count);
      }
      return call(0,'finish',{r,s,records});
    },
    close:()=>Promise.all(workers.map(w=>w.terminate()))
  };
}
