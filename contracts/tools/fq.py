"""Specialize the checked Fr source and proofs for the BN254 base field."""
from pathlib import Path
import sys

B = 1 << 64
R = B**4
fr = 21888242871839275222246405745257275088548364400416034343698204186575808495617
fq = 21888242871839275222246405745257275088696311157297823662689037894645226208583


def literals(p):
    inv = (-pow(p, -1, B)) % B
    for n in (p, R**2 % p, R % p):
        for i in range(4):
            yield f'0x{n // B**i % B:016x}'
    yield f'0x{inv:016x}'
    for n in (p, pow(R, -1, p), inv, p % B, (inv * (p % B) + 1) // B):
        yield str(n)


for src in Path('field').rglob('*'):
    if not src.is_file():
        continue
    dst = 'fq' / src.relative_to('field')
    s = src.read_text().replace('Rattle.field.', 'Rattle.fq.').replace('"field"', '"fq"').replace('Fr', 'Fq')
    for a, b in zip(literals(fr), literals(fq), strict=True):
        s = s.replace(a, b)
    if '--write' in sys.argv:
        dst.parent.mkdir(exist_ok=True, parents=True)
        dst.write_text(s)
    elif dst.read_text() != s:
        sys.exit(f'{dst} differs from specialization')
