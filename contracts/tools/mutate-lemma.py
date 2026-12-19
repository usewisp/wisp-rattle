"""Check a false variant in an AnTT source, restoring the original."""
from pathlib import Path
import os
import subprocess
import sys

name, filename, old, new = sys.argv[1:]
source = Path(filename)
crate = source.parts[0]
text = source.read_text()
assert old in text and old != new
try:
    source.write_text(text.replace(old, new, 1))
    run = subprocess.run(['tools/trial'], env={**os.environ, 'CRATE': crate},
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
finally:
    source.write_text(text)
if "do not show one build" in run.stdout:
    sys.exit("Stale interfaces. Rebuild the development target and retry.")
Path('checks', crate+'-'+name+'.log').write_text(f'{old} -> {new}\n'+run.stdout)
print(name, run.returncode, run.stdout[:200])
if run.returncode != 1 or 'error:' not in run.stdout:
    sys.exit(1)
