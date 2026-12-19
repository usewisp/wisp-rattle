"""Run from the module root after building //g1:g1.dev. One proof at a time."""
import os
import re
import subprocess
from pathlib import Path
import sys

failures = []
os.environ['CRATE'] = 'g1'
cases = {
    'Group': [
        ('valid','→ Valid x','→ Valid (xy 1 1)'),
        ('elim_right','≡ a','≡ b'),
        ('zero_sum','(a.y + b.y) % p ≡ 0','(a.y + b.y) % p ≡ 1'),
        ('finite','→ Fin a','→ Fin infinity'),
        ('not_inf','≡ false','≡ true'),
        ('flip','→ Edge b a m','→ Edge b b m'),
        ('vertical','→ Opp a b','→ Opp b b'),
        ('choose','Opp a b ⊎','Opp a a ⊎'),
        ('draw','(line a b.x m)','(line a b.y m)'),
        ('resolve','≡ m','≡ n'),
        ('evaluate','line a b.x m','line a a.x m'),
        ('triangle','sum a b ≡ s','sum a a ≡ s'),
        ('vertical_sum','≡ infinity','≡ a'),
        ('commute','≡ sum b a','≡ sum b b'),
        ('undo','sum s c ≡ a','sum s c ≡ b'),
        ('cancel_pair','sum (sum a b) c ≡ a','sum (sum a b) c ≡ c'),
        ('crossing','x * s.x + z * z','x * s.x + x * z'),
        ('secant','s.y + n * c.x','s.y + n * c.y'),
        ('next_edge','Edge s c n','Edge s c m'),
        ('horizontal','d * d + b.x','d * d + b.y'),
        ('meet','→ r ≡ v','→ s ≡ v'),
        ('oblique','sum c s ≡ sum a t','sum c s ≡ sum b t'),
        ('straight','sum c s ≡ sum a t','sum c s ≡ sum c t'),
        ('rotate','≡ sum a (sum b c)','≡ sum a (sum b b)'),
        ('assoc','≡ sum a (sum b c)','≡ sum b (sum b c)')],
    'Window': [
        ('initial','Rel id infinity','Rel id (xy 1 1)'),
        ('insert','(op x y)','(op x x)'),
        ('append','(op x y)','(op y y)'),
        ('suffix_step','quick a b','quick a a'),
        ('scatter_eq','bins n xs ds j','bins n xs ds 0'),
        ('drain_eq','walk i xs x y','walk i xs y x'),
        ('repeat_eq','doubles i x','doubles (suc i) x'),
        ('windows_eq','combine_windows k w h','combine_windows k h w'),
        ('ones_eq','ones n ps ns','ones (suc n) ps ns'),
        ('refinement','≡ fold n ps ns','≡ fold (suc n) ps ns'),
        ('empty','Good infinity','Good (xy 1 1)'),
        ('closed','Good (op a b)','Good (xy 1 1)'),
        ('left','≡ a','≡ infinity'),
        ('right','≡ a','≡ infinity'),
        ('swap','≡ op b a','≡ op b b'),
        ('group','≡ op a (op b c)','≡ op a (op a c)'),
        ('shuffle','op a c','op a d'),
        ('negative','op a (neg a)','op a a'),
        ('good','Good (copies i a)','Good (xy 1 1)'),
        ('plus','copies (i + j)','copies (i + i)'),
        ('distribute','op (copies i a) (copies i b)','op (copies i a) (copies i a)'),
        ('times','i * j','i + j'),
        ('bin_step','n / 2','n / 3'),
        ('binary','≡ copies n a','≡ copies (suc n) a'),
        ('entries','Table (bins n xs ds)','Table (λ j. xy 1 1)'),
        ('swept','Good (sweep n bs s)','Good (xy 1 1)'),
        ('linear','sweep n g t','sweep n g s'),
        ('vacant','≡ copies n s','≡ copies (suc n) s'),
        ('weight','≡ copies d x','≡ copies n x'),
        ('buckets','≡ total n xs ds','≡ total (suc n) xs ds'),
        ('zero_copies','≡ infinity','≡ xy 1 1'),
        ('limits','c ≤ 1','c ≤ 2'),
        ('smaller','+ carry h n','+ 1'),
        ('recode','≡ copies (n + c) a','≡ copies (n + c + 1) a'),
        ('valid_total','Good (total n xs ds)','Good (xy 1 1)'),
        ('column','≡ total n xs (adjusted ns cs)','≡ total n xs ns'),
        ('zeros','≡ infinity','≡ xy 1 1'),
        ('all_windows','≡ total n xs (adjusted ns cs)','≡ total n xs ns'),
        ('ones_good','Good (ones n ps ns)','Good (xy 1 1)'),
        ('fold_step','multiple 256','multiple 255'),
        ('restore','≡ fold n ps ns','≡ fold (suc n) ps ns'),
        ('general','≡ fold n ps ns','≡ fold (suc n) ps ns'),
        ('width_three','86 4','85 4'),
        ('walk_eq','≡ op a (sweep n bs s)','≡ op s (sweep n bs s)'),
        ('double_eq','2 ^ w','3 ^ w'),
        ('combine_eq','≡ windows k h n','≡ windows k w n'),
        ('window_msm','≡ fold n ps ns','≡ fold (suc n) ps ns'),
        ('small','86 3 4','86 3 5'),
        ('schedules','Schedule 13','Schedule 0')],
    'Order': [
        ('add', 'pow m a (i + j)', 'pow m a (i + i)'),
        ('base', '0 ≡ 1','0 ≡ 0'),
        ('bound','i < m','i < m - 1'),
        ('period','(i + n * k)','(1 + i + n * k)'),
        ('last','s 1','s 2'),
        ('peel','s (f * b)','s (f * b + 1)'),
        ('cover','x ≤ n','x ≤ suc n'),
        ('unit','% m ≡ 1','% m ≡ 0'),
        ('go','(k * i)','(k + i)'),
        ('iter','k) n ≡ 1','k) n ≡ 0'),
        ('certify','→ Field m','→ Field (m + m)'),
        ('compute','≡ calc l m a n','≡ calc l m a 0'),
        ('check','→ 1 < pow m a n','→ 2 < pow m a n')],
    'Curve': [
        ('inverse','inv d) ≡ 1','inv d) ≡ 0'),
        ('product','0 < times x y','1 < times x y'),
        ('double_curve','tangent a','tangent (xy a.y a.x)'),
        ('addition_curve','sum a b','sum a (xy b.y b.x)'),
        ('tangent_valid','Valid (tangent a)','Valid (xy 1 1)'),
        ('sum_valid','Valid (sum a b)','Valid (xy 1 1)')],
    'Scale': [
        ('scaled','B x z','B y z'),
        ('recover','z ≡ x','z ≡ y'),
        ('unique','≡ xy u v','≡ xy v u'),
        ('unpack','≡ xy x y','≡ xy y x'),
        ('extend','≡ B a','≡ B b'),
        ('project','line (xy x y) b m','line (xy y x) b m'),
        ('tangent_slope','times 2 v','times 3 v'),
        ('chord_slope','minus t v','minus v t'),
        ('dbl_values','s ≡ B u','s ≡ B v')],
    'Law': [
        ('double_ready','Ready (dbl a)','Ready (triple 0 0 1)'),
        ('common_ready','Ready (combine a u w v t z)','Ready (triple 0 0 1)'),
        ('mixed_ready','Ready (mixed a b)','Ready (triple 0 0 1)'),
        ('add_ready','Ready (both a b)','Ready (triple 0 0 1)'),
        ('doubling','tangent (norm a)','norm a'),
        ('chord','sum (xy x y) (xy b c)','sum (xy y x) (xy b c)'),
        ('join','sum A D','sum A A'),
        ('mixed_law','sum (norm a) b','xy 1 1'),
        ('add_law','sum (norm a) (norm b)','sum (norm a) (norm a)'),
        ('fast_closed','Valid (norm (dbl a))','Valid (xy 1 1)')]
}
def wanted(name):
    return len(sys.argv)==1 or name in sys.argv[1:] or name.split('-')[0] in sys.argv[1:]

for name, old, new in [
    ('fermat','specs.times x result ≡ 1','specs.times x result ≡ 0'),
    ('fast_identity','y: one()', 'y: zero()'),
    ('fast_double','plus(yz, yz)','plus(yz, yy)'),
    ('combine','sub(c, s)','sub(s, c)'),
    ('fast_add','mul(a.z, b.z)','mul(a.z, a.z)'),
    ('fast_mixed','mul(b.x, zz)','mul(b.y, zz)')]:
    if wanted(name):
        if name == 'fermat':
            log = Path('checks/g1-fermat.log')
            original_log = log.read_bytes()
            try:
                subprocess.run([sys.executable,'-B','tools/mutate.py',name,old,new],check=True)
                Path('checks/g1-fermat-inverse.log').write_bytes(log.read_bytes())
            finally:
                log.write_bytes(original_log)
        else:
            subprocess.run([sys.executable,'-B','tools/mutate.py',name,old,new],check=True)

cert = Path('g1/proofs/Certificate.antt').read_text()
cases['Certificate'] = [(m[1], 'Field '+m[2], 'Field '+str(int(m[2])+1))
    for m in re.finditer(r'^(?:pub )?(\w+) : Field (\d+)$',cert,re.M)]
for module, mutations in cases.items():
    path = Path('g1/proofs',module+'.antt')
    original = path.read_text()
    for name,old,new in mutations:
        label = module.lower()+'-'+name
        if not wanted(label):
            continue
        indent = '    ' if name in ('valid', 'elim_right') else ''
        start = re.search('^'+indent+r'(?:pub )?'+name+' :',original,re.M).start()
        assert old in original[start:original.index('\n'+indent+name+' ',start)]
        try:
            path.write_text(original[:start]+original[start:].replace(old,new,1))
            run = subprocess.run(['tools/trial'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        finally:
            path.write_text(original)
        Path('checks','g1-'+label+'.log').write_text(f'{module}.{name}: {old} -> {new}\n'+run.stdout)
        print(label,run.returncode,run.stdout[:70],flush=True)
        if run.returncode!=1 or 'error:' not in run.stdout:
            failures.append(label)
if failures:
    sys.exit(str(failures))
