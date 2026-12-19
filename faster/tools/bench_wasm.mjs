import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {randomBytes} from 'node:crypto';
import {Prover} from '../wasm/prover.mjs';

const [,,key,path,dir,count='1',file='wasm/target/wasm32-unknown-unknown/release/wisp_wasm.wasm']=process.argv;
const threads=Number(count);
const module=await WebAssembly.compile(readFileSync(file));
const z=readFileSync(key), w=readFileSync(path);
const p=threads===1 ? new Prover(module) : await (await import('./workers.mjs')).pool(module,z,w,threads);
if(threads===1) {p.put(0,z);p.put(1,w);}
const prime=21888242871839275222246405745257275088548364400416034343698204186575808495617n;
function blinder(){
  for(;;) {
    const x=randomBytes(32);
    x[0]&=63;
    if(BigInt('0x'+x.toString('hex'))<prime) return x.reverse();
  }
}
const median=xs=>[...xs].sort((a,b)=>a-b)[2];
const parse=[],prove=[],total=[];
let last;
try {
  for(let i=0;i<6;i++){
    const start=performance.now();
    await p.prepare();
    const parsed=performance.now();
    last=await p.compute(blinder(),blinder());
    const end=performance.now();
    if(i){parse.push(parsed-start);prove.push(end-parsed);total.push(end-start);}
  }
  mkdirSync(dir,{recursive:true});
  writeFileSync(dir+'/proof.json',last.proof);
  writeFileSync(dir+'/public.json',last.publicSignals);
  console.log(JSON.stringify({impl:'wasm',threads,node:process.version,warmups:1,runs:5,
    parse_ms:median(parse),prove_ms:median(prove),total_ms:median(total),
    peak_rss_kib:process.resourceUsage().maxRSS,parse_samples_ms:parse,prove_samples_ms:prove}));
} finally {await p.close?.();}
