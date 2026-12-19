import hashlib, json, os, subprocess, sys
from pathlib import Path
p,mode=sys.argv[1:]
node='node'
inputs=None
args=[]
if p=='scan':
    env=dict(os.environ,NODE_PATH=os.environ.get('NODE_PATH','node_modules'))
    rows=subprocess.check_output([node,'scan/tools/recovery.mjs'],env=env).splitlines()
    inputs=bytes.fromhex((rows[0]+rows[1]).decode())
    names=['scan 37 records','encode 24 hits']
    check='all encoded bytes equal'
else:
    args=['tree/tests/reference.txt']
    names=['tree full 100000','tree compact 100000']
    check='12 roots equal, all fixture paths verified'
ref=None
for exe,label in [(p+'/target/release/wisp_'+p,'rustc release'),('out/'+p+'-'+mode,'rattle stage2 '+mode)]:
    samples=[[],[]]
    for _ in range(1 if p=='tree' and mode=='O3' and label=='rustc release' else 5):
        run=subprocess.run([exe]+args,input=inputs,capture_output=True)
        if run.returncode:
            sys.exit(f'{exe}: {run.returncode} {run.stderr.decode()}')
        data=json.loads(run.stdout)
        if p=='scan':
            assert data['count']==37
            value=bytes.fromhex(data['hex'])
            assert len(value)==24*149
            times=[data['scan'][-1],data['hash'][-1]]
        else:
            assert len(data['roots'])==12
            value=run.stdout
            times=[int(t)/1e6 for t in run.stderr.splitlines()]
        if ref is None: ref=value
        assert ref==value
        for s,t in zip(samples,times,strict=True): s.append(t)
        print(exe,times,flush=True)
    if label=='rustc release' and mode=='O3': continue
    for name,values in zip(names,samples):
        path='measurements/'+name.replace(' ','-')+'-'+label.split()[-1]+'.samples.json'
        Path(path).write_text(json.dumps(dict(program=name,compiler=label,check=check,samples_ms=values,output_sha256=hashlib.sha256(value).hexdigest()),indent=2)+'\n')
    if p=='tree': Path('measurements/roots.json').write_bytes(ref)
    subprocess.run(['python3','tools/summary.py'],check=True,stdout=subprocess.DEVNULL)
