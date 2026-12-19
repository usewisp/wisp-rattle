import {require,hasher} from './reference.mjs'
import {dirname,join} from 'node:path'
import {writeFileSync,appendFileSync} from 'node:fs'
import {chromium} from './browser.mjs'
import assert from 'node:assert/strict'

const dist=dirname(require.resolve('privacycash'))
assert.equal(require(join(dist,'../package.json')).version,'1.2.3')
const file=join(dist,'utils/merkle_tree.js')
const {MerkleTree}=require(file)
const {MERKLE_TREE_DEPTH:depth}=require(join(dist,'utils/constants.js'))
assert.equal(depth,26)

// This function is also evaluated verbatim in the offline page.
function measure(MerkleTree,hasher,depth,n,fixture) {
  const leaf=i=>String(BigInt(i+1)*((1n<<224n)+1n))
  const heap=()=>{globalThis.gc();return typeof window==='undefined'?process.memoryUsage().heapUsed:performance.memory.usedJSHeapSize}
  const before=heap()
  const leaves=Array.from({length:n},(_,i)=>leaf(i))
  let t=performance.now()
  const tree=new MerkleTree(depth,hasher,leaves)
  const root=tree.root()
  const build=performance.now()-t
  const bytes=heap()-before
  const sample=n<=33?Array.from({length:n},(_,i)=>i):
    [...new Set([0,1,2,31,32,33,255,256,4095,4096,n>>1,n-2,n-1,...Array.from({length:16},(_,i)=>(i*7919+143)%n)])]
  if(fixture) return [n+' '+root,...sample.map(i=>{
    const p=tree.path(i)
    return [i,p.pathIndices.join(''),...p.pathElements].join(' ')
  })].join('\n')+'\n'
  let last
  t=performance.now()
  for(let i=0;i<10000;i++)last=tree.path(sample[i%sample.length])
  const pathUs=(performance.now()-t)/10
  if(last.pathIndices.length!==depth)throw Error('path')
  const target=leaf(n-1)
  t=performance.now()
  for(let i=0;i<20;i++)if(tree.indexOf(target)!==n-1)throw Error('index')
  const lookupUs=(performance.now()-t)*50
  const row={n,root,build,bytes,pathUs,lookupUs}
  const extra=Array.from({length:20000},(_,i)=>leaf(n+i))
  if(n===100000) {
    const copy=Object.assign(Object.create(MerkleTree.prototype),tree,{_layers:tree._layers.map(a=>a.slice())})
    t=performance.now()
    copy.bulkInsert(extra.slice(0,1000))
    row.bulk1000=performance.now()-t
    row.bulkRoot=copy.root()
  }
  t=performance.now()
  for(let i=0;i<1000;i++)tree.insert(extra[i])
  row.insert1000=performance.now()-t
  row.root1000=tree.root()
  if(row.bulkRoot && row.bulkRoot!==row.root1000)throw Error('append')
  if(n===1000000){
    const start=performance.now()
    for(let i=1000;i<20000;i++)tree.insert(extra[i])
    row.insert20000=row.insert1000+(performance.now()-start)
    row.root20000=tree.root()
  }
  return row
}

const mode=process.argv[2]
if(mode==='vectors'){
  let data=''
  for(const n of [1,2,3,33,4097,100000])data+=measure(MerkleTree,hasher,depth,n,true)
  writeFileSync('tests/reference.txt',data)
}else{
  const sizes=process.argv.slice(3).map(Number)
  async function run(fn,version){
    for(const n of sizes.length?sizes:[100000,1000000]){
      const row={mode,version,...await fn(n)}
      console.log(JSON.stringify(row))
      appendFileSync('measurements/js.jsonl',JSON.stringify(row)+'\n')
    }
  }
  if(mode==='node')await run(n=>measure(MerkleTree,hasher,depth,n),process.version)
  else if(mode==='chromium')await chromium(async(page,version)=>{
    const bundle=await require('esbuild').build({stdin:{resolveDir:dist,contents:`
      import {MerkleTree} from ${JSON.stringify(file)}
      import {WasmFactory} from '@lightprotocol/hasher.rs'
      globalThis.setup=WasmFactory.getInstance().then(h=>globalThis.run=n=>(${measure})(MerkleTree,h,${depth},n,false))
    `},bundle:true,write:false,platform:'browser',
      inject:[require.resolve('node-stdlib-browser/helpers/esbuild/shim')],
      plugins:[require('node-stdlib-browser/helpers/esbuild/plugin')({...require('node-stdlib-browser'),buffer:require.resolve('buffer/')})]})
    await page.addScriptTag({content:bundle.outputFiles[0].text})
    await page.evaluate(async()=>{await globalThis.setup})
    await run(n=>page.evaluate(n=>run(n),n),version)
  })
  else throw Error('use vectors, node or chromium')
}
