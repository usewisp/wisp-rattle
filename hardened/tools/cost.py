"""Interleave stage builds to reduce drift. Store one line of JSON per binary run."""
import json
import statistics
import subprocess
from pathlib import Path

stages = ['before', 'fields', 'group', 'unfiltered', 'msm', 'auth', 'after']
results = {stage: [] for stage in stages}
for order in [stages, stages[::-1], stages[3:]+stages[:3]]:
    for stage in order:
        raw = subprocess.check_output([f'target/{stage}/cost'])
        results[stage].append(json.loads(raw))
for stage, samples in results.items():
    medians = {k: statistics.median(x[k] for x in samples) for k in samples[0]}
    Path(f'measurements/{stage}-ns.json').write_text(json.dumps(medians)+'\n')
    print(json.dumps({'stage':stage, 'ns':medians}),flush=True)
Path('measurements/cost-runs.json').write_text(json.dumps(results, indent=2)+'\n')
