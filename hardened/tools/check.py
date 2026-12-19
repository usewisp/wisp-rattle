"""Verify that the published summary matches test receipts and measured costs."""
import csv
import json
import statistics
from pathlib import Path

root=Path('measurements')
def read(name):
    return json.loads((root/(name+'.json')).read_text())
report=read('summary')
assert report['release_tests']==report['native_tests']=={
    'groth16':11,'poseidon':11,'scan':6,'ignored_file_tests':2}
assert report['proof_interop']==read('proof')
assert report['host_benchmarks']==read('hosts')
for mode,tests in report['wasm_poseidon'].items():
    assert tests==read('poseidon-'+mode)
    assert tests['passed'] and tests['counts']==[10000]*4
text=Path('README.md').read_text()
for name,result in report['native_volume'].items():
    assert read(name)==result
    assert result['passed'] and result['seconds']>=600 and result['seed']==724539
    assert f"{result['count']:,}" in text
for stage,runs in read('cost-runs').items():
    assert len(runs)==3
    for key in runs[0]:
        assert report['native_ns'][stage][key]==statistics.median(run[key] for run in runs)
with (root/'panic-sites.csv').open() as f:
    lines={}
    for row in csv.DictReader(f):
        module=Path(row['module'])
        if module not in lines:
            lines[module]=module.read_text().splitlines()
        assert row['source'] in lines[module][int(row['line'])-1]
for d in ['groth16','poseidon','scan']:
    original=Path('..')/d/'tests'
    for test in original.rglob('*'):
        if test.is_file():
            assert test.read_bytes()==(Path(d,'tests')/test.relative_to(original)).read_bytes()
print('Summary, benchmarks, original test fixtures and panic index agree.')
