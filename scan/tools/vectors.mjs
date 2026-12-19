import {randomBytes,createCipheriv,createHash,createHmac} from 'node:crypto'
for(let i=0;i<4096;i++){
 const key=randomBytes(32), iv=randomBytes(16), msg=randomBytes(i%337), mac=randomBytes(i%101)
 const enc=(mode,k,v,data)=>createCipheriv(mode,k,v).setAutoPadding(false).update(data)
 const aes=key.subarray(0,16)
 const g=createCipheriv('aes-256-gcm',key,iv.subarray(0,12))
 const ct=g.update(msg)
 g.final()
 const digest=(alg,data=msg)=>createHash(alg).update(data).digest()
 const signature=randomBytes(64)
 const viewing=digest('keccak-256',signature)
 console.log([key,iv,msg,mac,digest('sha256'),digest('keccak-256'),createHmac('sha256',mac).update(msg).digest(),
 enc('aes-128-ecb',aes,null,iv),enc('aes-256-ecb',key,null,iv),enc('aes-128-ctr',aes,iv,msg),ct,g.getAuthTag(),
 createHmac('sha256',signature.subarray(16,31)).update(iv).update(msg).digest(),
 signature,digest('sha256',signature.subarray(0,31)),viewing,digest('keccak-256',viewing)].map(x=>x.toString('hex')).join(','))
}
