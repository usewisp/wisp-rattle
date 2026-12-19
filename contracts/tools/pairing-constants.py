"""Public exponent bits and twist multipliers for BN254."""
from pathlib import Path
q = 21888242871839275222246405745257275088696311157297823662689037894645226208583
r = 21888242871839275222246405745257275088548364400416034343698204186575808495617
u = 4965661367192848881
exponent, rem = divmod(q**12 - 1, r)
assert rem == 0

def mul(a,b):
    x,y = a
    z,t = b
    return ((x*z-y*t)%q, (x*t+y*z)%q)

def coeff(k):
    x = (1,0)
    for b in bin(k*(q-1)//6)[2:]:
        x = mul(x,x)
        if b == '1':
            x = mul(x,(9,1))
    return x

def words(x):
    return 'Words(' + ', '.join(hex(x >> i & (2**64-1)) for i in range(0,256,64)) + ')'

with Path('pairing/src/constants.rt').open('w') as f:
    print('use fq::Words;',file=f)
    for j in (2,3):
        for component, x in zip('RI',coeff(j)):
            print(f'pub const C{j}{component}: Words = {words(x)};',file=f)
    for name,s in [('ATE',bin(6*u+2)[3:]),('EXP',bin(exponent)[2:])]:
        print(f'pub const {name}: [bool; {len(s)}] = [',file=f)
        for i in range(0,len(s),12):
            print('    '+', '.join('true' if b=='1' else 'false' for b in s[i:i+12])+',',file=f)
        print('];',file=f)
with Path('pairing/specs/Constants.antt').open('w') as f:
    print('from Rattle.tower.specs use Ext, pair',file=f)
    for j in (2,3):
        x,y=coeff(j)
        print(f'\nabbrev pub c{j} : Ext\nc{j} = pair {x} {y}',file=f)
