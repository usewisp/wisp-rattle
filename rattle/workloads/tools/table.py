from pathlib import Path
import json
data = json.loads(Path('measurements/summary.json').read_text())
modes=['rustc release', 'rattle stage2 dev','rattle stage2 O3']
rows={}
for row in data:
    name=row['program']
    mode=row['compiler']
    assert mode not in rows.setdefault(name,{})
    rows[name][mode]=row['ms']
print('| Workload | rustc release | Stage 2 dev | Stage 2 O3 | O3 / rustc |')
print('|---|---:|---:|---:|---:|')
for name in sorted(rows):
    values=rows[name]
    cells=[f'{values[k]:,.4f}' if k in values else 'pending' for k in modes]
    ratio=f'{values[modes[2]]/values[modes[0]]:.2f}×' if modes[2] in values else 'pending'
    print('| '+' | '.join([name]+cells+[ratio])+' |')
