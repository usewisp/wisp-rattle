import {buildBn128, Scalar} from 'ffjavascript';
import {writeFileSync} from 'node:fs';
import {createHash} from 'node:crypto';

const curve = await buildBn128(true);
const sample = i => Scalar.fromRprLE(createHash('sha256').update(String(i)).digest()) % curve.r;
const save = (name, data) => writeFileSync('tests/vectors/' + name, Buffer.concat(data));
const le = n => {
  const b = new Uint8Array(32);
  Scalar.toRprLE(b, 0, n, 32);
  return b;
};
for (const [name, F] of [['fq', curve.F1], ['fr', curve.Fr]]) {
  const out = [];
  for (let i=0;i<32;i++) {
    const x=F.e([0n,1n,F.p-1n,F.p-2n][i] ?? sample(i));
    const y=F.e(i<4 ? F.p-1n : sample(100+i));
    out.push(le(F.toObject(x)), le(F.toObject(y)), x);
    for (const z of [F.add(x,y), F.sub(x,y), F.neg(x), F.mul(x,y), F.square(x),
                     i===0 ? F.zero : F.inv(x), F.exp(x, F.toObject(y))]) out.push(le(F.toObject(z)));
  }
  save(name, out);
}
const affine = (G,p) => G.toAffine(p);
for (const [name,G] of [['g1',curve.G1],['g2',curve.G2]]) {
  const out=[];
  for(let i=0;i<8;i++){
    const a=G.timesScalar(G.g,sample(i)), b=G.timesScalar(G.g,sample(i+1));
    const k=sample(300+i);
    out.push(le(k));
    for(const p of [a,b,G.double(a),G.add(a,b),G.timesScalar(a,k),G.add(G.double(a),G.double(b))])
      out.push(affine(G,p));
  }
  save(name,out);
}
for(const [name,G] of [['msm1',curve.G1],['msm2',curve.G2]]){
  let p=G.g, k=42n;
  const bases=[], scalars=[];
  for(let i=0;i<4096;i++){
    bases.push(affine(G,p));
    scalars.push(le(k));
    p=G.add(p,G.g);
    k=(k*k+17n)%curve.r;
  }
  const result=await G.multiExpAffine(new Uint8Array(Buffer.concat(bases)),new Uint8Array(Buffer.concat(scalars)));
  save(name,[bases[0],affine(G,result)]);
}
{
  const F=curve.Fr, n=65536;
  const a=new Uint8Array(n*32);
  for(let i=0;i<n;i++) a.set(F.e(BigInt(i*i+17)),32*i);
  const f=await F.fft(a);
  const inv=await F.ifft(a);
  const odd=await F.fft(await F.batchApplyKey(inv,F.one,F.w[17]));
  const out=[];
  for(const v of [f,inv,odd]){
    for(const i of [0,1,2,3,42,12345,32768,65535]) out.push(v.slice(i*32,i*32+32));
  }
  save('ntt',out);
}
