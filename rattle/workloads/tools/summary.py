import json
from pathlib import Path
from statistics import median

folder = Path('measurements')
rows = []
def add(name, compiler, check, samples):
    assert len(samples) == 5
    rows.append(dict(program=name, compiler=compiler, check=check, ms=round(median(samples), 6)))

for mode, name in [('rustc release', 'wisp_poseidon'), ('rattle stage2 dev', 'poseidon-dev'), ('rattle stage2 O3', 'poseidon-O3')]:
    path = folder / (name + '.jsonl')
    if not path.exists():
        continue
    runs = list(map(json.loads, path.read_text().splitlines()))
    if len(runs) < 5:
        continue
    if name == 'wisp_poseidon':
        ref = runs[0]
    for run in runs:
        assert run['verified'] and run['n'] == 200000 and run['leaves'] == 4096
        for field in ('chain_digest','root','commitment','nullifier'):
            assert run[field] == ref[field], (name,field)
    for workload, field, check, factor in [
        ('decimal chain', 'ns_per_hash', 'digest equal', 0.2),
        ('raw chain', 'raw_ns_per_hash', 'digest equal', 0.2),
        ('4096 leaves', 'build_ns', 'root equal, path verified', 1e-6)
    ]:
        add('poseidon ' + workload, mode, check, [x[field]*factor for x in runs])

for path in sorted(folder.glob('*.samples.json')):
    run = json.loads(path.read_text())
    add(run['program'], run['compiler'], run['check'], run['samples_ms'])
(folder/'summary.json').write_text(json.dumps(rows,indent=2)+'\n')
for r in rows:
    print('| {program} | {compiler} | {ms:.3f} | {check} |'.format(**r))
