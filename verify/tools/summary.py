"""Record medians of five measured samples. Regenerates the README tables."""
from statistics import median
import json
from pathlib import Path
base=Path('measurements')
native=json.loads((base/'native.json').read_text())
hosts=json.loads((base/'hosts.json').read_text())
assert native['pairs']==250
counts={entry['signals']:entry['cases'] for entry in native['groups']}
assert counts=={1:515,2:516,4:518,7:21}
for report in [native['rustc'],native['rattle'],*native['wasm'].values()]:
    assert report['correct']==sum(counts.values())
    assert report['accepted']==754
assert len(hosts['runs'])==16
summary={}
def five(x):
    assert len(x)==5
    return round(median(x),5)
for name in ['rustc','rattle']:
    assert native[name]["batches"]==84
    s={}
    for data in native[name]['samples_ns']:
        cols=list(zip(*data['runs']))
        names=['parse_ms','verify_ms','prepare_ms','prepared_verify_ms','batch4_ms']
        s[data['signals']]={n:five([x/1e6 for x in v]) for n,v in zip(names,cols)}
    summary[name]=s
for group in hosts['runs']:
    samples=group['samples']
    cols=['cold_ms','peak_rss_kib','linear_bytes','load_ms','parse_ms','prepare_ms','workers']
    row={k:five([v[k] for v in samples]) for k in cols if k in samples[0]}
    row['warm_ms']=five([five(v['warm_ms']) for v in samples])
    if 'load_ms' in row:
        row['prepared_ms']=five([five(v['prepared_ms']) for v in samples])
        row['load_and_cold_ms']=five([v['load_ms']+v['cold_ms'] for v in samples])
    summary.setdefault(group['host']+'_'+group['impl'],{})[group['signals']]=row
for rows in summary.values():
    assert rows.keys()==counts.keys()
assert len(summary)==6
(base/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
tables=['| Compiler | Signals | Parse key | Verify | Prepare | Prepared verify | Batch of four |','|---|---:|---:|---:|---:|---:|---:|']
for name in ['rustc','rattle']:
    for n,row in summary[name].items():
        tables.append(f'| {name} | {n} | '+' | '.join(f'{x:.3f}' for x in row.values())+' |')
tables.extend(['','| Host | Signals | Wasm load | Wasm first incl. parse | Wasm warm | Prepare | Prepared | snarkjs cold | snarkjs warm | Wasm RSS MiB | snarkjs RSS MiB |','|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|'])
for host in ['node','chromium']:
    for n,w in summary[host+'_wasm'].items():
        j=summary[host+'_snarkjs'][n]
        tables.append(f"| {host} | {n} | {w['load_ms']:.2f} | {w['cold_ms']:.2f} | {w['warm_ms']:.2f} | {w['prepare_ms']:.2f} | {w['prepared_ms']:.2f} | {j['cold_ms']:.2f} | {j['warm_ms']:.2f} | {w['peak_rss_kib']/1024:.1f} | {j['peak_rss_kib']/1024:.1f} |")
body='\n'.join(tables)
print(body)
doc=Path('README.md')
if doc.exists():
    before,_,after=doc.read_text().split('<!-- timings -->')
    doc.write_text(before+'<!-- timings -->\n'+body+'\n<!-- timings -->'+after)
