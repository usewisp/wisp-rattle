import {readFileSync,writeFileSync} from 'node:fs'
const bytes=readFileSync('target/feed.bin')
for(const n of [10000,100000,1000000]){
 let p=0
 for(let i=0;i<n;i++)p+=40+bytes.readUInt32LE(p+4)
 writeFileSync('target/range-0-'+n+'.bin',bytes.subarray(0,p))
 let end=p
 for(let i=0;i<1000;i++)end+=40+bytes.readUInt32LE(end+4)
 writeFileSync('target/range-'+n+'-'+(n+1000)+'.bin',bytes.subarray(p,end))
}
