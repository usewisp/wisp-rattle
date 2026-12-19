"""Run against disposable test inputs only, after authorization for public parameters."""
import json, subprocess, sys
from pathlib import Path

p, mode, z, w = sys.argv[1:]
node = 'node'
ref = 'groth16/target/release/wisp_groth16'
dest = Path('measurements')
def prove(exe, n, r, s, d):
    d.mkdir(exist_ok=True, parents=True)
    public = d / 'public.json'
    run = subprocess.run([exe, z, w, str(n), str(r), str(s), public], capture_output=True)
    if run.returncode:
        sys.exit(f'{exe} exited {run.returncode}: {run.stderr.decode()}')
    (d/'proof.json').write_bytes(run.stdout)
    return (run.stdout,public.read_bytes()), int(run.stderr)/1e6

expected,_ = prove(ref,1,123456789,987654321,dest/'fixed')
for n in [1,4]:
    for label,exe in [('rustc release',p+'/target/release/wisp_groth16'),('rattle stage2 '+mode,'out/'+p+'-'+mode)]:
        if mode=='O3' and label=='rustc release':
            continue
        prefix = f'{p}-{n}-{label.split()[-1]}'
        samples=[]
        for i in range(5):
            pair,ms=prove(exe,n,123456789,987654321,Path('out')/prefix)
            assert pair == expected, prefix
            samples.append(ms)
            print(prefix,i,ms,flush=True)
        check='proof and public JSON byte-identical'
        if label.startswith('rattle'):
            d=dest/prefix
            other,_=prove(exe,n,424242,777777,d)
            assert other[0]!=expected[0] and other[1]==expected[1]
            ok=subprocess.check_output([node,'../groth16/tools/verify.mjs',z,d])
            assert json.loads(ok)['verified']
            (d/'verify.log').write_bytes(ok)
            check+=', second proof verified'
        (dest/(prefix+'.samples.json')).write_text(json.dumps(dict(program=f'{p} {n}T',compiler=label,check=check,samples_ms=samples),indent=2)+'\n')
        subprocess.run(['python3','tools/summary.py'],check=True,stdout=subprocess.DEVNULL)
