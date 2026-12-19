const {readFileSync:read,writeFileSync:write}=require('node:fs')
const files={rust:'rust-groth16.wasm',rattle:'staged.wasm',data:'staged.data'}
const assets=Object.fromEntries(Object.entries(files).map(([name,file])=>[name,read('out/'+file).toString('base64')]))
write('race3/artifacts.js','globalThis.assets='+JSON.stringify(assets)+'\n')
