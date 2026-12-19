# Separate arithmetic from bucket bookkeeping in the sampling build.
from pathlib import Path
p=Path("run/base/src/field.rs")
s=p.read_text().replace('#[inline(always)]\npub(crate) fn mont','#[inline(never)]\npub(crate) fn mont')
p.write_text(s)
p=Path("run/base/src/msm.rs")
s=p.read_text().replace('    fn batch(', '    #[inline(never)]\n    fn batch(')
start=s.index('                let (dx, dy)')
end=s.index('            }\n            live.truncate',start)
first=s[start:end].replace('continue;','return;').replace('pending.push((d, product','pending.push((d, *product').replace('product = product','*product = *product')
s=s[:start]+'''                queue(p,q,d,&mut sums,&mut product,&mut pending);
'''+s[end:]
start=s.index('                let slope =')
end=s.index('            }\n        }\n        // Sparse',start)
last=s[start:end].replace('prefix * inv','prefix * *inv').replace('inv = inv','*inv = *inv')
s=s[:start]+'''                apply(d,prefix,dx,dy,qx,&mut inv,&mut sums);
'''+s[end:]
s+='''
#[inline(never)]
fn queue<F:Coordinate>(p:Affine<F>,q:Affine<F>,d:usize,sums:&mut [Affine<F>],product:&mut F,pending:&mut Vec<(usize,F,F,F,F)>){
'''+first+'''
}
#[inline(never)]
fn apply<F:Coordinate>(d:usize,prefix:F,dx:F,dy:F,qx:F,inv:&mut F,sums:&mut [Affine<F>]){
'''+last+'''
}
'''
p.write_text(s)
