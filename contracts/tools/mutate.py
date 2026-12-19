"""Run one false variant and restore the source even on a failed trial."""
from pathlib import Path
import os, subprocess, sys
name, old, new = sys.argv[1:4]
crate = os.getenv("CRATE", "field")
source = Path(crate, 'src', 'lib.rt')
if not source.exists():
    source = source.with_name('main.rt')
text = source.read_text()
start = text.index('fn ' + name + '(') if 'fn '+name+'(' in text else text.index('fn '+name+'<')
end = text.index('\n}', start)
assert old in text[start:end] and old != new
try:
    source.write_text(text[:start]+text[start:end].replace(old,new,1)+text[end:])
    run = subprocess.run(['tools/trial', name], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
finally:
    source.write_text(text)
if "do not show one build" in run.stdout:
    sys.exit("Stale interfaces. Rebuild the development target and retry.")
log = Path('checks', crate+'-'+name+'.log')
log.write_text(f'{old} -> {new}\n'+run.stdout)
print(name, run.returncode, run.stdout[:350])
if run.returncode != 1 or 'error:' not in run.stdout:
    sys.exit(1)
