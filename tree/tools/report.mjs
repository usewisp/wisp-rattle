import {readFileSync,writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'

const partial=process.argv.includes('--partial')
const read=name=>readFileSync('measurements/'+name+'.jsonl','utf8').trim().split('\n').filter(Boolean).map(JSON.parse)
const native=read('native'),wasm=read('wasm'),js=read('js'),chunked=read('chunked'),reserved=read('reserved')
const meter=read('meter'),[late]=read('late')
const ns=[100000,1000000], hosts=['native','node','chromium'],layouts=['full','compact'],counts=[1,2,4,8]
const data=[...native,...wasm].filter(r=>ns.includes(r.n))
const roots=new Map()
function root(n,value){
  assert.match(value,/^\d+$/)
  if(roots.has(n))assert.equal(value,roots.get(n),'root at '+n)
  roots.set(n,value)
}
for(const r of [...native,...wasm,...js,...chunked,...reserved,...meter,late]){
  root(r.n,r.root)
  for(const k of [1000,20000])if(r['root'+k])root(r.n+k,r['root'+k])
  if(r.bulkRoot)root(r.n+1000,r.bulkRoot)
}
for(const n of ns)for(const k of [1000,20000]){
  assert(native.some(r=>r.n===n+k&&r.layout==='full'&&r.count===8))
}
const ref=(mode,n)=>js.find(r=>r.mode===mode&&r.n===n)
const get=(mode,n,layout,w)=>data.find(r=>r.mode===mode&&r.n===n&&r.layout===layout&&r.count===w)
const summary=[]
const round=x=>+x.toFixed(5)
function add(item,config,unit,x,today){
  assert(Number.isFinite(x)&&x>=0,item+' '+config)
  if(today!==undefined)assert(Number.isFinite(today)&&today>=0)
  summary.push({item,config,today:today===undefined?null:round(today),new:round(x),unit})
}
for(const n of ns)for(const mode of hosts){
  const old=ref(mode,n)
  if(!partial && mode!=='native')assert(old&&old.bytes>0&&old.root1000&&(n===100000?old.bulkRoot:old.root20000))
  for(const layout of layouts){
    const config=mode+' '+layout+' N='+n
    for(const count of counts){
      const r=get(mode,n,layout,count)
      if(partial&&!r)continue
      assert(r,config+' '+count)
      add('bulk build',config+' workers='+count,'ms',r.build,old?.build)
      if(mode!=='native')add('worker startup',config+' workers='+count,'ms',r.init)
      if(count!==(mode==='native'?1:8))continue
      add('retained tree',config,'bytes',r.bytes,old?.bytes)
      add('one path',config,'us',r.pathUs,old?.pathUs)
      add('lookup last',config,'us',r.lookupUs,old?.lookupUs)
      add('snapshot size',config,'bytes',r.snapshot)
      for(const op of ['save','load'])add('snapshot '+op,config,'ms',r[op])
      if(mode!=='native'){
        for(const field of ['mainHeap','workerHeap','endHeap'])add('wasm '+field,config+' workers=8','bytes',r[field])
      }
      for(const k of [1000,20000]){
        assert(r['root'+k])
        add('append '+k,config,'ms',r['append'+k],old?.['insert'+k])
        add('append '+k+' growth',config,'bytes',r['growth'+k])
        if(mode==='native'){
          add('append '+k+' allocator calls',config,'calls',r['alloc'+k]+r['realloc'+k])
          add('append '+k+' requested',config,'bytes',r['requested'+k])
        }
      }
      if(old?.bulk1000)add('append 1000 vs bulkInsert',config,'ms',r.append1000,old.bulk1000)
    }
  }
}
for(const r of chunked){
  const config=r.mode+' compact N='+r.n+' workers=8 chunked'
  add('bulk build',config,'ms',r.build,ref(r.mode,r.n)?.build)
  add('wasm mainHeap',config,'bytes',r.mainHeap)
  add('wasm workerHeap',config,'bytes',r.workerHeap)
}
for(const r of reserved){
  for(const k of [1000,20000]){
    const config='native '+r.layout+' N='+r.n+' reserved'
    assert.equal(r['alloc'+k]+r['realloc'+k],0)
    add('append '+k,config,'ms',r['append'+k])
    add('append '+k+' allocator calls',config,'calls',0)
    add('reserve before '+k,config,'ms',r['reserve'+k])
  }
}
add('late watch','native compact N='+late.n,'ms',late.watch)
add('late watch growth','native compact N='+late.n,'bytes',late.growth)
for(const r of meter){
  const config=r.mode+' '+r.layout+' N='+r.n
  for(const k of [1000,20000]){
    add('append '+k+' allocator calls',config,'calls',r['alloc'+k]+r['realloc'+k])
    add('append '+k+' requested',config,'bytes',r['requested'+k])
  }
}
if(!partial){
  assert.equal(meter.length,4)
  assert.equal(data.length,48)
  assert.equal(chunked.length,4)
  assert.equal(reserved.length,2)
}
writeFileSync('measurements/summary.json',JSON.stringify(summary,null,2)+'\n')
console.log(summary.length+' measurements, matching roots',Object.fromEntries(roots))
if(partial && data.length<48)process.exit(0)

const f=(v,d=2)=>v==null?'—':v.toFixed(d)
const mb=v=>f(v/1e6,3)
const rows=[]
function table(title,header,body){
  rows.push('### '+title,'','| '+header.join(' | ')+' |','|'+header.map((_,i)=>i?'---:':'---').join('|')+'|')
  for(const line of body)rows.push('| '+line.join(' | ')+' |')
  rows.push('')
}
const tag=r=>[r.mode,r.layout||'JS',r.n===100000?'100k':'1M'].join(' ')
const samples=data.filter(r=>r.count===(r.mode==='native'?1:8))
const refs=js.filter(r=>ns.includes(r.n))
table('Retained memory and persistence',['Host, layout, N','Tree MB','Snapshot MB','Save ms','Load ms'],
  samples.map(r=>[tag(r),mb(r.bytes),mb(r.snapshot),f(r.save),f(r.load)]))
table('Build time in seconds',['Host, layout, N','JS','1','2','4','8','8 startup ms'],
  samples.map(r=>[tag(r),!ref(r.mode,r.n)?'—':f(ref(r.mode,r.n).build/1000,3),...counts.map(c=>f(get(r.mode,r.n,r.layout,c).build/1000,3)),f(r.init)]))
table('WASM linear memory with eight workers',['Host, layout, N','Build s','Main MB','Workers MB','Main after sync MB'],
  [...samples.filter(r=>r.mode!=='native'),...chunked].map(r=>[tag(r)+(r.chunked?' chunked':''),f(r.build/1000,3),mb(r.mainHeap),mb(r.workerHeap),mb(r.endHeap)]))
table('JS reference',['Host, N','Heap MB','Build s','Path µs','Lookup µs','1k bulk s','1k insert s','20k insert s'],
  refs.map(r=>[tag(r),mb(r.bytes),f(r.build/1000,3),f(r.pathUs,3),f(r.lookupUs),r.bulk1000?f(r.bulk1000/1000,3):'—',f(r.insert1000/1000,3),r.insert20000?f(r.insert20000/1000,3):'—']))
table('Queries and incremental sync',['Host, layout, N','Path µs','Lookup µs','+1k ms','+20k ms','+1k bytes','+20k bytes'],
  samples.map(r=>[tag(r),f(r.pathUs,3),f(r.lookupUs,3),f(r.append1000),f(r.append20000),r.growth1000,r.growth20000]))
table('Native allocations from one million leaves',['Layout','Batch','alloc','realloc','Total requested bytes','Reserve ms','Reserved append ms','Calls in reserved append'],
  reserved.flatMap(r=>[1000,20000].map(k=>{
    const t=get('native',r.n,r.layout,1)
    return [r.layout,k,t['alloc'+k],t['realloc'+k],t['requested'+k],f(r['reserve'+k]),f(r['append'+k]),r['alloc'+k]+r['realloc'+k]]
  })))
table('WASM allocations from one million leaves',['Host and layout','Batch','alloc','realloc','Total requested bytes'],
  meter.flatMap(r=>[1000,20000].map(k=>[r.mode+' '+r.layout,k,r['alloc'+k],r['realloc'+k],r['requested'+k]])))
const file='README.md'
const doc=readFileSync(file,'utf8')
const re=/<!-- tables -->[\s\S]*?<!-- end tables -->/
assert(re.test(doc))
writeFileSync(file,doc.replace(re,()=>['<!-- tables -->',...rows,'<!-- end tables -->'].join('\n')))
