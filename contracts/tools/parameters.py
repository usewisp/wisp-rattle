"""Flatten the sibling crate's reduced Montgomery constants without reordering limbs."""
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
P = 21888242871839275222246405745257275088548364400416034343698204186575808495617
ROUNDS = {2: 56, 3: 57, 4: 56, 5: 60}


def render():
    source = (ROOT.parent / 'poseidon/src/params.rs').read_text()
    arrays = dict(re.findall(r'static ([CMKPS][2-5]): .*? = \[(.*?)\n\];', source, re.S))
    out = ['// See tools/parameters.py. Entries are four little-endian Montgomery limbs.']
    for t, n in ROUNDS.items():
        sizes = [(n + 8) * t, t * t, t + n, t * t, n * (2 * t - 1)]
        out += ['', f'pub static T{t}: [u64; {4 * sum(sizes)}] = [']
        for name, size in zip('CMKPS', sizes):
            key = f'{name}{t}'
            words = re.findall(r'0x[0-9a-f]{16}', arrays[key])
            assert len(words) == 4 * size, key
            out.append('    // ' + key)
            for i in range(0, len(words), 4):
                entry = words[i:i+4]
                assert sum(int(v, 16) << (64*j) for j, v in enumerate(entry)) < P
                out.append('    ' + ', '.join(entry) + ',')
        out.append('];')
    return '\n'.join(out) + '\n'


if __name__ == '__main__':
    (ROOT / 'poseidon/src/params.rt').write_text(render())
