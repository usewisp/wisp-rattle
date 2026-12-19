"""Emit straight-line Montgomery columns. Validate carry bounds as integers."""
from pathlib import Path
out = []
def emit(s):
    out.append(s)

emit("""// Regenerate with python3 tools/limbs.py and cargo fmt.
// Base B = 2^W. Column i of a*b + m*p depends only on m[0..i)
// until cancellation. We propagate one carry per column, keeping
// R = 2^256 by shortening the ninth cancellation digit.
// At W=30 columns 0..7 have <=16 products, bounded with carry by
// 16*(B-1)*B. Column 8 has 14 full products and four short ones.
// At W=29 even 18 full products fit. See the generator's bound check.
use super::{reduce, Words};
#[cfg(feature="radix29")]
const W:usize=29;
#[cfg(not(feature="radix29"))]
const W:usize=30;

#[inline(always)]
fn digit(v:Words,i:usize)->u64{
 let bit=i*W;
 let j=bit/64;
 let s=bit%64;
 let mut x=v[j]>>s;
 if s+W>64 && j<3{x|=v[j+1]<<(64-s)}
 x&((1<<W)-1)
}

#[inline(always)]
pub(super) fn product<const SQUARE:bool>(a:Words,b:Words,p:Words,inv:u64)->Words{
 let mask=(1u64<<W)-1;
 let last=(1u64<<(256-8*W))-1;""")
for t in 'abp':
    for i in range(9):
        emit(f' let {t}{i}=digit({t},{i});')
for w in (29,30):
    limb=[(1<<w)-1]*8+[(1<<(256-8*w))-1]
    carry=0
    for k in range(17):
        col=carry+2*sum(limb[i]*limb[k-i] for i in range(9) if 0<=k-i<9)
        assert col<2**64
        carry=col>>w
for k in range(17):
    pairs=[(i,k-i) for i in range(9) if 0<=k-i<9]
    square=' + '.join(f'a{i}*a{j}'+('*2' if i!=j else '') for i,j in pairs if i<=j)
    normal=' + '.join(f'a{i}*b{j}' for i,j in pairs)
    terms=[f'(if SQUARE{{{square}}}else{{{normal}}})']
    if k==0: terms[0]=terms[0][1:-1]
    if k: terms.append(f'(t{k-1}>>W)')
    terms.extend(f'm{i}*p{j}' for i,j in pairs if i<k)
    emit(' let v='+' + '.join(terms)+';')
    if k<9:
        emit(f' let m{k}=v.wrapping_mul(inv)&'+('mask;' if k<8 else 'last;'))
        emit(f' let t{k}=v+m{k}*p0;')
    else:
        emit(f' let t{k}=v;')
emit(' let mut r=[0u64;4];')
for i in range(8,17):
    emit(' let x='+ (f't{i}&mask;' if i<16 else 't16;'))
    if i==8:
        emit(' r[0]=x>>(256-8*W);')
    else:
        emit(f' let bit={i}*W-256; let j=bit/64;let s=bit%64;r[j]|=x<<s;')
        if i<16:
            emit(' if s+W>64 && j<3{r[j+1]|=x>>(64-s)}')
emit(' reduce(r,p)\n}')
Path('src/field').mkdir(exist_ok=True)
Path('src/field/columns.rs').write_text('\n'.join(out)+'\n')
