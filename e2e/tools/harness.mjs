import {prove as wallet, parseProofToBytesArray, parseToBytesArray} from './wallet.mjs';
import {pool} from './pool.mjs';
const now=()=>performance.now();
let run;

export async function sample({side,input,final}) {
  performance.clearResourceTimings();
  if(final && side==='new'){
    const {prove}=await import('./prove.mjs');
    const start=now();
    const result=await prove(input);
    const end=now();
    const t=window.trace;
    const times={circuit:t.circuit,builder:t.builder,witness:t.witness,key:t.key,
      setup:t.ready-t.key-t.keyParse,parse:t.keyParse+t.witnessParse,
      serialize:t.serialize,total:end-start,prove:t.prove};
    times.beforeProve=times.total-times.serialize-times.prove;
    times.witnessTotal=times.builder+times.witness;
    times.keyReady=times.key+times.setup+times.parse-(t.witnessParse||0);
    t.transfers=performance.getEntriesByType('resource').filter(r=>/circuit2|e2e.wasm/.test(r.name)).map(r=>[new URL(r.name).pathname,r.transferSize,r.encodedBodySize]);
    const digest=await crypto.subtle.digest('SHA-256',lastWTNS);
    return {times,trace:t,...decode(result),digest:Array.from(new Uint8Array(digest)),
      hc:navigator.hardwareConcurrency};
  }
  const t=window.trace={};
  let result;
  const start=now();
  if(side==='today') {
    result=await wallet(input,'./circuit2');
  } else {
    const w={type:'mem'};
    await snarkjs.wtns.calculate(input,'./circuit2.wasm',w);
    t.calculate=now()-start;
    window.lastWTNS=w.data;
    const setup=now();
    if(!run) {
      const z=new Uint8Array(await (await fetch('./circuit2.zkey')).arrayBuffer());
      t.key=now()-setup;
      const module=await WebAssembly.compileStreaming(fetch('./prover.wasm'));
      run=await pool(module,z,Math.min(navigator.hardwareConcurrency,8));
    } else t.key=0;
    t.staging=now()-setup-t.key;
    result=await run(t,w.data);
  }
  const serialize=now();
  const proofBytes=parseProofToBytesArray(result.proof);
  const publicSignals=parseToBytesArray(result.publicSignals);
  const end=now();
  const decoded=decode({proofBytes,publicSignals});
  if(JSON.stringify(decoded.publicSignals)!==JSON.stringify(result.publicSignals)) throw Error('signal encoding');
  const sections=[4,5,6,7,8,9].reduce((a,i)=>a+(t['section'+i]||0),0);
  if(side==='today') t.parse=t.open-t.key+t.header+sections;
  if(!Number.isFinite(t.key+t.parse+t.circuit+t.calculate)) throw Error(JSON.stringify(t));
  const times={circuit:t.circuit,builder:t.builder,witness:t.calculate-t.circuit-t.builder,
    key:t.key,setup:t.staging||0,parse:t.parse,serialize:end-serialize,total:end-start};
  times.prove=serialize-start-t.calculate-t.key-times.setup-t.parse;
  times.beforeProve=times.total-times.serialize-times.prove;
    times.witnessTotal=times.builder+times.witness;
    times.keyReady=times.key+times.setup+times.parse-(t.witnessParse||0);
    t.transfers=performance.getEntriesByType('resource').filter(r=>/circuit2|e2e.wasm/.test(r.name)).map(r=>[new URL(r.name).pathname,r.transferSize,r.encodedBodySize]);
    const digest=await crypto.subtle.digest('SHA-256',lastWTNS);
  return {times,trace:t,...decoded,digest:Array.from(new Uint8Array(digest)),
    hc:navigator.hardwareConcurrency,workers:window.curve_bn128?.tm.workers.length};
}

// Verify what the chain receives, including the Fq2 component order.
export function decode({proofBytes:{proofA:a,proofB:b,proofC:c},publicSignals}) {
  function number(v, i=0) {
    if (v.length<i+32) throw Error('Short coordinate');
    return v.slice(i,i+32).reduce((n,b)=>(n<<8n)+BigInt(b),0n).toString();
  }
  if(a.length!==64||b.length!==128||c.length!==64||publicSignals.some(v=>v.length!==32)) throw Error('Invalid chain encoding');
  const proof={protocol:'groth16',curve:'bn128',pi_a:[number(a),number(a,32),'1'],
    pi_b:[[number(b,32),number(b)],[number(b,96),number(b,64)],['1','0']],
    pi_c:[number(c),number(c,32),'1']};
  return {proof,publicSignals:publicSignals.map(v=>number(v))};
}
