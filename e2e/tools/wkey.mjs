import {createRequire} from 'node:module';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';
const {zKey}=createRequire(import.meta.url)('snarkjs');
const [source,circuit,out='target/circuit2.wkey']=process.argv.slice(2);
if(!source||!circuit) throw Error('Expected input.zkey circuit.wasm [output.wkey]');
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
mkdirSync('target',{recursive:true});
const bytes=readFileSync(source);
let vk;
try {vk=await zKey.exportVerificationKey(bytes);}
finally {await globalThis.curve_bn128?.terminate();}
const ids={source:sha(bytes),vk:sha(JSON.stringify(vk)),circuit:sha(readFileSync(circuit))};
writeFileSync('target/ids.bin',Buffer.from(ids.source+ids.vk,'hex'));
const result=execFileSync('cargo',['run','--release','--bin','bench','--',source,'target/ids.bin',out],{encoding:'utf8'});
ids.wkey=sha(readFileSync(out));
writeFileSync(out+'.json',JSON.stringify(ids,null,2)+'\n');
process.stdout.write(result);
