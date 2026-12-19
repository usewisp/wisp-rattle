"""Collect completed measurements and refresh the tables at the end of README."""
import json
import platform
import re
import subprocess
from pathlib import Path

root = Path("measurements")
def read(stem):
    return json.loads((root / (stem + ".json")).read_text())

stages = ['before', 'fields', 'group', 'unfiltered', 'msm', 'auth', 'after']
costs = {s: read(s+'-ns') for s in stages}
hosts = read('hosts')
proof = read('proof')
assert proof['identical'] and all(x['identical'] for x in hosts['scan'])
suites = {}
for name in ['field','curve','msm','ntt','formats','poseidon','scan']:
    s = read(name)
    assert s['passed'] and s['seconds'] >= 600 and s['suite']==name and s['count']>0
    suites[name] = s
cpu = next(line.split(':',1)[1].strip() for line in Path('/proc/cpuinfo').read_text().splitlines() if line.startswith('model name'))
rustc = subprocess.check_output(['rustc','--version'],text=True).strip()
def results(suffix):
    native = {}
    ignored = 0
    for name in ['groth16','poseidon','scan']:
        log=(root/f'test-{name}{suffix}.txt').read_text()
        tests=re.findall(r'test result: ok[.] (\d+) passed; 0 failed; (\d+) ignored;',log)
        assert tests and 'test result: FAILED' not in log
        native[name]=sum(int(n) for n,_ in tests)
        ignored+=sum(int(n) for _,n in tests)
    native['ignored_file_tests']=ignored
    return native
native=results('')
release=results('-release')
assert native==release
scan_log=(root/'test-scan-wasm.txt').read_text()
assert 'WASM error handling and worker boundaries passed' in scan_log
assert 'Padded slots and session reset passed' in scan_log
report = {
    'status':'functional checks passed, security assurance incomplete',
    'machine':{'cpu':cpu,'arch':platform.machine(),'kernel':platform.release(),'node':hosts['node'],'rustc':rustc},
    'native_tests': native,
    'release_tests':release,
    'proof_interop':proof,
    'wasm_poseidon':{variant:read('poseidon-'+variant) for variant in ['scalar','wide','simd']},
    'wasm_scan':{'worker_boundaries':True,'session_reset':True,'padded_slots':True},
    'native_volume':suites,
    'native_ns':costs,
    'stage_order':stages,
    'native_method':'CPU 6, median of three interleaved process medians, each seven batches after warmup. Per operation except fr_mul_100.',
    'native_after_before_ratio':{k:round(costs['after'][k]/v,4) for k,v in costs['before'].items()},
    'host_benchmarks':hosts,
    'timing_leakage':{'performed':False,'welch_t_before':None,'welch_t_after':None},
    'independent_security_audit':False,'formal_panic_proof':False,'guaranteed_erasure':False,
    'real_circuit_tested':False,
}
(root/'summary.json').write_text(json.dumps(report,indent=2)+'\n')
lines=[]
write=lines.append
write(f"{cpu}, {platform.machine()} Linux {platform.release()}, {rustc}, Node {hosts['node']}. The host was shared with other jobs. Small differences may be scheduler or frequency noise. These numbers measure throughput only. There are no Welch t-values. A statistical result would still fall short of a proof.")
write('''
### Native costs

`tools/cost.rs` uses rustc -O, with overflow checks enabled for scan as in its release profile. CPU 6, one warm-up, median of seven timed batches per process, then median of three process runs in different stage orders. Values are **nanoseconds per operation**, except the multiply row which is per 100 dependent products. [Batch medians](measurements/cost-runs.json) include all stages.

| Workload | Before | After | After / before |
|---|---:|---:|---:|''')
labels={'fr_mul_100':'100 Fr multiplies','fr_inv':'Fr inversion','g1_scale':'G1 scalar multiply','msm128':'G1 MSM, 128 terms','parse_w':'Witness parse','parse_z':'Proving table parse','proof8':'Eight-wire proof','hash2':'Poseidon hash2','merkle_root':'26-level path root','parse_decimal':'Decimal parse','decimal':'Decimal formatting','aes256':'AES-256 block','trial':'V2 trial, 116-byte envelope','legacy_owned':'Legacy text note','scanner_init_drop':'Scanner setup and drop'}
for k,v in costs['before'].items():
    end=costs['after'][k]
    write(f'| {labels[k]} | {v:,} | {end:,} | {end/v:.2f}× |')
write('''
### Incremental costs

Each row compares the named stage with the preceding build on the **same** workload. Changes within a stage are measured together. The unfiltered intermediate retains the original window algorithm to isolate the zero/one input shortcut. Its 128 public test scalars contain 32 zeros, 32 ones and 64 sequence values. The final MSM has no such shortcut, even on public wires.

| Stage | Workload | Previous ns | Stage ns | Change |
|---|---|---:|---:|---:|''')
steps=[
    ('fields','Masked fields and fixed power loop',['fr_mul_100','fr_inv','hash2']),
    ('fields','Decimal conversion',['parse_decimal','decimal']),
    ('group','Point exceptions and scalar windows',['g1_scale','msm128']),
    ('unfiltered','Remove input shortcuts',['msm128']),
    ('msm','Full-table MSM, checked prover, serial scratch clearing',['msm128','proof8','parse_w','parse_z']),
    ('auth','Masked Merkle and mint operations',['merkle_root']),
    ('auth','Masked CTR, key-state cleanup',['trial','scanner_init_drop']),
    ('after','Full decoding, padded result and cleanup',['trial','legacy_owned'])]
for stage,desc,keys in steps:
    for k in keys:
        a=costs[stages[stages.index(stage)-1]][k]
        b=costs[stage][k]
        write(f'| {desc} | {labels[k]} | {a:,} | {b:,} | {(b/a-1)*100:+.1f}% |')
p=hosts['proof']
write(f"""
### Node and end-to-end measurements

[Host runs](measurements/hosts.json) used the same synthetic inputs on both implementations. The eight-wire Wasm prover, including result copying and serialization after preparation, took {p['before']['median_ms']:.2f} ms before and {p['after']['median_ms']:.2f} ms after, median of nine runs. The native microbenchmark excludes JSON formatting. No extrapolation to the production circuit was made.

Poseidon uses 5,000 chained hashes and 1,024 leaves. Each host runs one timed chain after a warm-up. Chain digest, tree root, commitment and nullifier agree with the reference.

| Host | Raw before ns/hash | Raw after | Decimal before ns/hash | Decimal after |
|---|---:|---:|---:|---:|""")
for host in ['native','wasm']:
    a,b=(hosts['poseidon'][stage][host] for stage in ['before','after'])
    write(f"| {host} | {a['raw_ns_per_hash']:,} | {b['raw_ns_per_hash']:,} | {a['ns_per_hash']:,} | {b['ns_per_hash']:,} |")
write('''
Compact scanner times are median **milliseconds** over three warm runs following one cold run. All encoded hits agreed byte for byte with the SDK, including the worker and hybrid runs.

| Frames | Hits | Host | Scan before | Scan after | Hash before | Hash after |
|---:|---:|---|---:|---:|---:|---:|''')
for row in hosts['scan']:
    for host in ['native','wasm']:
        a,b=(row[stage][host] for stage in ['before','after'])
        write(f"| {row['n']:,} | {row['hits']} | {host} | {a['median_scan_ms']:.2f} | {b['median_scan_ms']:.2f} | {a['median_hash_ms']:.2f} | {b['median_hash_ms']:.2f} |")
write(f"""
The new padded Wasm path scanned, hashed and copied 10,000 slots in {hosts['scan'][0]['padded']['median_ms']:.2f} ms, median of three warm runs. Its selected records matched the compact result. There was no padded baseline.

### Native functional volume

Each iteration completed with its assertions enabled. No observed mismatch, panic, parser deadline expiry or false hit. The counts are executed cases, including repeated fixtures.

| Suite | Seconds | Iterations |
|---|---:|---:|""")
for name,s in suites.items():
    write(f"| {name} | {s['seconds']:.3f} | {s['count']:,} |")
readme=Path('README.md')
header=readme.read_text().split('\n## Measurements\n')[0]
readme.write_text(header+'\n## Measurements\n\n'+'\n'.join(lines)+'\n')
