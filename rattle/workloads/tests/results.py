"""Validate saved checks without running a benchmark or reading any setup data."""
from pathlib import Path
from collections import Counter
import hashlib
import json
from statistics import median
import subprocess

folder = Path('measurements')
def load(path):
    return json.loads(path.read_text())

summary = load(folder/'summary.json')
modes = ['rustc release','rattle stage2 dev','rattle stage2 O3']
assert Counter(x['compiler'] for x in summary) == {k:13 for k in modes}
index = {(r['program'],r['compiler']):r for r in summary}
assert len(index)==39
assert all(sorted(r)==['check','compiler','ms','program'] and r['ms']>0 for r in summary)
for path in folder.glob('*.samples.json'):
    run=load(path)
    assert len(run['samples_ms'])==5
    item=index[run['program'],run['compiler']]
    assert item['ms']==round(median(run['samples_ms']),6)
    assert item['check']==run['check']

for name,mode in zip(['wisp_poseidon','poseidon-dev','poseidon-O3'],modes):
    runs=list(map(json.loads,(folder/(name+'.jsonl')).read_text().splitlines()))
    assert len(runs)==5
    if mode==modes[0]: ref=runs[0]
    for row in runs:
        for field in ['chain_digest','root','commitment','nullifier']:
            assert row[field]==ref[field]
        assert row['verified'] and row['n']==200000 and row['leaves']==4096
    for key,workload,scale in [('ns_per_hash','decimal chain',.2),('raw_ns_per_hash','raw chain',.2),('build_ns','4096 leaves',1e-6)]:
        assert index['poseidon '+workload,mode]['ms']==round(median(row[key]*scale for row in runs),6)

roots = [line.split()[1] for line in Path('tree/tests/reference.txt').read_text().splitlines() if len(line.split())==2]
assert len(roots)==6
assert load(folder/'roots.json')['roots']==[r for r in roots for _ in range(2)]
digest = hashlib.sha256((folder/'roots.json').read_bytes()).hexdigest()
assert all(load(p)['output_sha256']==digest for p in folder.glob('tree-*.samples.json'))
for label in ['release','dev','O3']:
    hashes = {load(folder/f'{part}-{label}.samples.json')['output_sha256'] for part in ['scan-37-records','encode-24-hits']}
    assert len(hashes)==1
    if label=='release': baseline=hashes
    if label=='dev': assert hashes==baseline

proofs=[load(p) for p in folder.glob('squares-*.json') if not p.name.endswith('.samples.json')]
assert len(proofs)==18 and all(p['verified'] for p in proofs)
assert len({p[k]['signals'] for p in proofs for k in ('ref','other')})==1
for pair in ('ref','other'):
    assert len({p[pair]['proof'] for p in proofs})==1
assert proofs[0]['ref']['proof']!=proofs[0]['other']['proof']
for name in ['poseidon','scan','tree','groth16','faster','radix29']:
    for mode in ['dev','O3']:
        path=Path('out')/f'{name}-{mode}'
        assert path.read_bytes()[:4]==b'\x7fELF'
        assert path.with_suffix('.log').read_text().startswith('note: this build checks no proof')
assert subprocess.check_output(['python3','tools/table.py'],text=True).strip() in Path('README.md').read_text()
print('39 medians, 12 executables, fixture roots, output fingerprints and stored proof comparisons passed')
