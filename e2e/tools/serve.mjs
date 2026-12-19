import {createServer} from 'node:http';
import {readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {dirname, join} from 'node:path';
import {once} from 'node:events';
import {gzipSync, brotliCompressSync, constants} from 'node:zlib';
const require = createRequire(import.meta.url);
const packageFile = (pkg, file) => readFileSync(join(dirname(require.resolve(pkg)), file), 'utf8');

// Add clocks to the installed browser bundle in memory. Fail closed on source drift.
function instrument() {
  let js = packageFile('snarkjs', 'snarkjs.js');
  function surround(line, name, after = '') {
    const from=js.indexOf('async function '+(name==='calculate'?'groth16FullProve': ['circuit','builder'].includes(name)?'wtnsCalculate':'groth16Prove')+'(');
    if(from<0 || js.indexOf(line,from)<0) throw Error('Ambiguous timing hook ' + line);
    js = js.slice(0,from)+js.slice(from).replace(line, () => `const start_${name}=performance.now();
      ${line}
      globalThis.trace.${name}=performance.now()-start_${name};${after}`);
  }
  surround('await wtnsCalculate(input, wasmFile, wtns, wtnsCalcOptions);','calculate','globalThis.lastWTNS=wtns.data;');
  surround('const fdWasm = await readExisting(wasmFileName);','circuit');
  surround('const wc = await builder(wasm, options);','builder');
  surround('const {fd: fdZKey, sections: sectionsZKey} = await readBinFile(zkeyFileName, "zkey", 2);','open');
  surround('const zkey = await readHeader$1(fdZKey, sectionsZKey, undefined, options);','header');
  for (let i=4;i<=9;i++) {
    const line = js.match(new RegExp('const buff\\w+ = await readSection\\(fdZKey, sectionsZKey, '+i+'\\);'))[0];
    surround(line,'section'+i);
  }
  const mark = 'const buff = await fetch(o).then( function(res) {';
  js = js.replace(mark, 'const beforeFetch=performance.now(), url=o;'+mark)
    .replace('data: buff\n                };','data: buff\n                }; if(url.endsWith(".zkey")) globalThis.trace.key=performance.now()-beforeFetch;');
  return js;
}
export function variants(data) {
  return {raw:data, gzip:gzipSync(data,{level:9}),
    br:brotliCompressSync(data,{params:{[constants.BROTLI_PARAM_QUALITY]:6}})};
}
export async function serve(final=false, timed=true) {
  const files = new Map();
  const sizes = {};
  function add(name, data, kind='text/javascript', encoding, immutable=false) {
    files.set('/'+name,{data:Buffer.from(data), kind, encoding, immutable});
  }
  function asset(name, path) {
    const bytes=readFileSync(path);
    sizes[name]={};
    for (const [enc,b] of Object.entries(variants(bytes))) {
      add(name,b,name.endsWith('.wasm')?'application/wasm':'application/octet-stream',
        enc==='raw'?null:enc,true);
      sizes[name][enc]=b.length;
      files.set('/'+enc+'/'+name,files.get('/'+name));
    }
    files.set('/'+name,files.get('/gzip/'+name));
  }
  const release='wasm/target/wasm32-unknown-unknown/release/';
  asset('circuit2.wasm','../../ref/circuit2.wasm');
  asset('circuit2.zkey','../../ref/circuit2.zkey');
  asset('prover.wasm','../groth16/'+release+'wisp_wasm.wasm');
  if(final) {
    asset('circuit2.wkey','target/circuit2.wkey');
    asset('e2e.wasm',release+'e2e_wasm.wasm');
    add('manifest.json',readFileSync('browser/manifest.json'),'application/json');
    for (const name of ['prove','witness']) {
      let js=readFileSync('browser/'+name+'.mjs','utf8');
      if(timed && name==='prove') js=js.replace('return {proofBytes, publicSignals};',
        'window.trace=t; window.lastWTNS=witness; return {proofBytes, publicSignals};');
      add(name+'.mjs',js);
    }
    add('saving.bin',Buffer.alloc(126151*32),'application/octet-stream');
  }
  add('poseidon.wasm',readFileSync('../poseidon/'+release+'wisp_poseidon_wasm.wasm'),'application/wasm');
  add('prover.mjs',readFileSync('../groth16/wasm/prover.mjs'));
  add('snark.js',timed?instrument():packageFile('snarkjs','snarkjs.js'));
  add('ff.mjs',packageFile('ffjavascript','browser.esm.js'));
  const wallet=packageFile('privacycash','utils/prover.js');
  add('wallet.mjs', "import {utils} from './ff.mjs'; const utilsTyped=utils, groth16Typed=globalThis.snarkjs?.groth16;\n"+
    wallet.slice(wallet.indexOf('async function prove(')));
  add('','<script>window.trace={}</script><script src="/snark.js"></script>','text/html');
  for(const name of ['harness','deposit']) add(name+'.mjs',readFileSync('tools/'+name+'.mjs'));
  for(const name of ['pool']) add(name+'.mjs',readFileSync('browser/'+name+'.mjs'));
  const server=createServer((req,res)=>{
    const file=files.get(req.url.split('?')[0]);
    if (!file || req.method!=='GET') return res.writeHead(404).end();
    res.setHeader('Content-Type',file.kind);
    res.setHeader('Content-Length',file.data.length);
    res.setHeader('Cache-Control',file.immutable?'public, max-age=3600, immutable':'no-store');
    if (file.encoding) res.setHeader('Content-Encoding',file.encoding);
    res.end(file.data);
  });
  server.listen(0,'127.0.0.1');
  await once(server,'listening');
  return {server,url:'http://127.0.0.1:'+server.address().port+'/',sizes};
}

if (import.meta.main) console.log((await serve(true,false)).url);
