"""Write the public exponent in scan order. The proof checks its numeric value."""
from pathlib import Path
q = 21888242871839275222246405745257275088696311157297823662689037894645226208583
bits = ['true' if c == '1' else 'false' for c in bin(q - 2)[2:]]
assert len(bits) == 254
with Path('g1/src/exponent.rt').open('w') as f:
    print('pub const BITS: [bool; 254] = [', file=f)
    for i in range(0, len(bits), 12):
        print('    ' + ', '.join(bits[i:i+12]) + ',', file=f)
    print('];', file=f)
