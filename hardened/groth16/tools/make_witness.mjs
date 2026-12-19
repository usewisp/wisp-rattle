// Offline fresh SOL deposit with two dummy spends. No transaction is sent.
import {randomBytes} from 'node:crypto';
import {WasmFactory} from '@lightprotocol/hasher.rs';
import {wtns} from 'snarkjs';
import assert from 'node:assert/strict';

const [,,wasm,output]=process.argv;
assert(wasm && output,'make_witness.mjs circuit2.wasm test.wtns');
process.umask(0o077);
const hasher=await WasmFactory.getInstance();
const hash=(...values)=>hasher.poseidonHashString(values);
const random=()=>BigInt('0x'+randomBytes(31).toString('hex')).toString();
const priv=random(), pub=hash(priv);
const mintAddress='11111111111111111111111111111112';
const depth=26;
let root='0';
for(let i=0;i<depth;i++) root=hash(root,root);
const inBlinding=[random(),random()], outBlinding=[random(),random()];
const inAmount=['0','0'], outAmount=['1000000','0'];
const commitment=(amount,blind)=>hash(amount,pub,blind,mintAddress);
const inputNullifier=inBlinding.map(blind=>{
  const c=commitment('0',blind);
  return hash(c,'0',hash(priv,c,'0'));
});
const input={
  root, inputNullifier, mintAddress,
  outputCommitment:outAmount.map((amount,i)=>commitment(amount,outBlinding[i])),
  publicAmount:outAmount[0],
  // A disposable public field element replaces the transaction metadata hash.
  extDataHash:random(),
  inAmount, inPrivateKey:[priv,priv], inBlinding,
  inPathIndices:[0,0], inPathElements:[Array(depth).fill('0'),Array(depth).fill('0')],
  outAmount, outBlinding, outPubkey:[pub,pub]
};
await wtns.calculate(input,wasm,output,{sanityCheck:true});
