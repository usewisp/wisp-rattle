"""Reproduce the generator and factor witnesses checked by Order.antt."""
import subprocess
from pathlib import Path

seen = set()
lines = ['''from Rattle.g1.crate.proofs.Order use Field, certify, last, peel, compute, check
from std.Path use refl

two : Field 2
two = certify 2 1 omega (compute 1 2 1 1 omega omega) (last 2 1 1)
''']

def emit(n):
    if n == 2:
        return 'two'
    name = 'field' + str(n)
    if n in seen:
        return name
    seen.add(n)
    fs = list(map(int, subprocess.check_output(['factor', str(n-1)]).split()[1:]))
    a = next(a for a in range(2, n) if all(pow(a, (n-1)//f, n) != 1 for f in fs))
    l = n.bit_length()
    s = 1
    proof = [f'pub {name} : Field {n}', f'{name} =',
             f'    let full = compute {l} {n} {a} {n-1} omega omega in',
             f'    certify {n} {a} omega full']
    for f in fs:
        sub = emit(f)
        t = (n-1)//f
        proof.append(f'    (peel {n} {a} {s} {f} {t//s} {t} omega omega {sub} refl full (check {l} {n} {a} {t} omega omega omega)')
        s *= f
    proof.append(f'    (last {n} {a} {s})' + ')' * len(fs))
    lines.append('\n'.join(proof)+'\n')
    return name

main = emit(21888242871839275222246405745257275088696311157297823662689037894645226208583)
lines.append(f'pub fq : Field {main[5:]}\nfq = {main}\n')
Path('g1/proofs/Certificate.antt').write_text('\n'.join(lines))
