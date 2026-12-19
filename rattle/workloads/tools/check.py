"""Run the library checking steps without invoking a build system."""
from pathlib import Path
import os, re, shlex, subprocess, sys, time

root = Path(os.path.relpath(os.environ.get('R','../../../rattle/src/rattle')))
rattle = root/'build/stage2/rattle'
pilot = '--core-only' in sys.argv
out = Path('out/core-only' if pilot else 'out/check')
out.mkdir(parents=True, exist_ok=True)
os.environ['ANTT_CACHE_DIR'] = str(out/'antt')
os.environ['PATH'] = str(root/'build/cargo/release')+':'+os.environ['PATH']
log = Path('measurements/core-only.log' if pilot else 'measurements/check.log')
def record(line):
    with log.open('a') as f:
        print(line,file=f)
def step(crate, action, suffix, options):
    dest = out/(crate+'.'+suffix)
    if action=='logic': dest=out/'logic'
    args=list(map(str,[rattle,action,'--crate-name',crate,'--threads',4,'--output',dest,*options]))
    record('$ '+shlex.join(args))
    print(action,crate,flush=True)
    start=time.monotonic()
    with log.open('a') as f:
        run=subprocess.run(args,stdout=f,stderr=subprocess.STDOUT)
    status=f'exit {run.returncode} after {time.monotonic()-start:.2f} s'
    print(status,flush=True)
    record(status)
    if run.returncode: sys.exit(1)

# Use the bootstrap's existing call table as read-only input.
mapping={'antt:std':'antt/lib','antt:native':'antt/lib/native','antt:reals':'antt/lib/reals',
         'antt:text':'antt/lib/native-text','logic/linux/table':'build/call-table'}
manifest=out/'logic.hashes'
args=['--logic-hashes',manifest]
rules=(root/'bazel/BUILD.bazel').read_text().split('name = "linux_logic"')[0]
with manifest.open('wb') as target:
    for label,lib in re.findall(r'"//(.*?)": "(\w+)",',rules):
        src=root/mapping.get(label,label.replace('antt:','antt/port/'))/'src'
        paths=sorted(str(path.relative_to(src)) for path in src.rglob('*.antt'))
        assert paths,src
        subprocess.run(['bash',root/'bazel/hash_library.sh',lib,src,*paths],stdout=target,check=True)
        args.extend(['--logic',f'{lib}={src}'])
assert args[-1].startswith('RattleReordering=')
record(f'export ANTT_CACHE_DIR={out}/antt')
record(f'export PATH={root}/build/cargo/release:$PATH')
if not (out/'logic/libraries').exists():
    step('checked_logic','logic','',args)
args+=['--checked-logic',out/'logic']
deps={'core':[], 'os':['core'], 'access':['core','os'], 'global':['core'],
      'alloc':['core','global'], 'heap':['core','access','os'],
      'std':['core','access','alloc','global','heap','os'], 'buyback':['core','std']}
if pilot:
    deps={'core':[], 'buyback':['core']}
depth={'core':2,'os':1,'access':0,'alloc':6,'heap':4,'std':9}
def below(crate):
    return {name for d in deps[crate] for name in [d,*below(d)]}
def inputs(option,ext,crates):
    return [x for d in crates for x in [option,out/(d+'.'+ext)]]
for name,direct in deps.items():
    own=name=='buyback'
    folder=Path('contracts') if own else root/'library'/name
    source=folder/'src/lib.rt'
    libs=[d for d in deps if d in below(name)]
    flags=['--library-crates',','.join(libs+([] if own else [name]))]
    interface=inputs('--interface','rti',direct)
    codegen=inputs('--codegen-interface','rtc',direct)
    if not own and not (out/(name+'.rti')).exists():
        step(name,'interface','rti',flags+interface+codegen+['--codegen-output',out/(name+'.rtc'),source])
    prior=inputs('--contracts','contracts',libs)
    common=args+interface+prior
    if name in ('heap','std','alloc'): common+=codegen
    if name in depth: common+=['--max-type-depth',depth[name]]
    specs=[]
    proofs=[]
    for file in sorted(folder.rglob('*.antt')):
        path=file.relative_to(folder)
        if path.parts[0]=='specs':
            specs+=['--antt',f'{path.relative_to("specs")}={file}']
        if path.parts[0]=='proofs':
            proofs+=['--antt',f'{path.relative_to("proofs")}={file}']
            if path.parts[1] in ('Impls','Impls.antt'):
                specs+=['--antt',f'../{path}={file}']
    end=['--untracked',source]
    if own or not (out/(name+'.contracts')).exists():
        step(name,'contracts','contracts',flags+common+specs+end)
    if own:
        step(name,'theorem','theorem',common+['--contracts',out/'buyback.contracts']+proofs+end)
        step(name,'typing','typing',args+prior+[out/'buyback.theorem'])
