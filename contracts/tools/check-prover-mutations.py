"""Replay negative checks in sequence, after building the dev targets."""
import os
from pathlib import Path
import subprocess
import sys


def reject(crate, name, old, new):
    subprocess.run(['python3', '-B', 'tools/mutate.py', name, old, new],
                   env=dict(os.environ, CRATE=crate), check=True)


if not sys.argv[1:] or 'fq' in sys.argv:
    for path in sorted(Path('checks').glob('field-*.log')):
        name = path.stem[6:]
        if name == 'build' or '-' in name:
            continue
        old, new = path.read_text().splitlines()[0].split(' -> ')
        if name == 'one':
            old, new = 'c58f0d9d', 'c58f0d9e'
        reject('fq', name, old, new)

mutants = {
    'radix': [
        ('fft', 'a.len(), w', 'a.len(), square(w)'),
        ('layer', 't = mul(t, w)', 't = mul(t, r)'),
    ],
    'scalar_mul': [
        ('half', '(n.1 % 2)', '(n.2 % 2)'),
        ('scan', 'n.0 % 2 == 0', 'n.0 % 2 == 1'),
        ('scalar_mul', 'to_words(n), 256', 'to_words(n), 255'),
        ('msm', 'scalars[i]', 'scalars[0]'),
    ],
    'arithmetic': [('main', 'v[1]', 'v[2]')],
    'ntt': [
        ('butterfly', 'sub(u, t)', 'sub(t, u)'),
        ('root8', 'c1bd5e80', 'c1bd5e81'),
        ('fft2', '[x, y]', '[y, x]'),
        ('fft4', 'fft2(a, c)', 'fft2(a, b)'),
        ('fft8', 'mul(square(w), w)', 'square(w)'),
    ],
    'g1': [
        ('fermat', 'pow_bits(x,', 'pow_bits(one(),'),
        ('pow_bits', 'mul(acc, x)', 'mul(acc, acc)'),
        ('identity', 'z: zero()', 'z: one()'),
        ('is_identity', '&&', '||'),
        ('on_curve', 'from_u64(3)', 'from_u64(4)'),
        ('jacobian', 'z: one()', 'z: zero()'),
        ('to_affine', 'mul(mul(a.y, ii), i)', 'mul(a.y, ii)'),
        ('line', 'sub(a.x, x)', 'sub(x, a.x)'),
        ('double', 'from_u64(3)', 'from_u64(2)'),
        ('add_mixed', '{ double(p) }', '{ identity() }'),
        ('add', 'to_affine(q)', 'to_affine(p)'),
    ],
}
for crate, variants in mutants.items():
    if not sys.argv[1:] or crate in sys.argv:
        for mutation in variants:
            reject(crate, *mutation)
