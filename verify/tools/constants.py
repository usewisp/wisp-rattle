"""BN parameter, twisted Frobenius multipliers and test vectors."""
from pathlib import Path
u=4965661367192848881
q=36*u**4+36*u**3+24*u*u+6*u+1
r=q-6*u*u
assert (q**4-q*q+1)==r*(q**3+q*q*(6*u*u+1)+q*(-36*u**3-18*u*u-12*u+1)-36*u**3-30*u*u-18*u-2)
def mul(z,w):
    a,b=z
    c,d=w
    return (a*c-b*d)%q,(a*d+b*c)%q
def power(z,n):
    out=(1,0)
    while n:
        if n%2: out=mul(out,z)
        z=mul(z,z)
        n//=2
    return out
def words(x):
    return '['+','.join(hex((x>>i)&(2**64-1)) for i in range(0,256,64))+']'
def fq(x):
    return f'Fq::raw({words((x<<256)%q)})'
def fq2(z):
    return f'Fq2({fq(z[0])},{fq(z[1])})'
xi=(9,1)
out=['// Regenerate with tools/constants.py and cargo fmt.', 'use crate::{fq::Fq,g2::Fq2};',
     f'pub const U:u64={u};', f'pub const ATE:u128={6*u+2};',
     f'pub const TWIST_B:Fq2={fq2(mul((3,0),power(xi,q*q-2)))};']
for i in range(1,6):
    out.append(f'pub const FROB{i}:Fq2={fq2(power(xi,i*((q-1)//6)))};')
Path('src/constants.rs').write_text('\n'.join(out)+'\n')
exp=(q**12-1)//r
Path('tests/data').mkdir(exist_ok=True)
Path('tests/data/exponent.rs').write_text('['+','.join(hex((exp>>i)&(2**64-1)) for i in range(0,exp.bit_length(),64))+']\n')
# Find a twist point by taking an Fq2 square root without cofactor clearing.
b=mul((3,0),power(xi,q*q-2))
for x in range(1,100):
    a,c=(x**3+b[0])%q,b[1]
    norm=pow((a*a+c*c)%q,(q+1)//4,q)
    for sign in [norm,-norm]:
        y=pow((a+sign)*pow(2,-1,q)%q,(q+1)//4,q)
        z=c*pow(2*y,-1,q)%q
        if mul((y,z),(y,z))==(a,c):
            Path('tests/data/twist.rs').write_text(f'("{x}","{y}","{z}")\n')
            break
    else:
        continue
    break
