"""Reproduce the BN254 GLV reciprocal and endomorphism constants."""
r=21888242871839275222246405745257275088548364400416034343698204186575808495617
q=21888242871839275222246405745257275088696311157297823662689037894645226208583
a=9931322734385697763
b=147946756881789319000765030803803410728
c=a+b
assert a*c+b*b==r
lam=a*pow(b,-1,r)%r
assert (lam**2+lam+1)%r==0
def add(P,Q):
    if not P: return Q
    if not Q: return P
    x,y=P
    u,v=Q
    if x==u and y!=v:return None
    t=(3*x*x*pow(2*y,-1,q) if x==u else (y-v)*pow(x-u,-1,q))%q
    z=(t*t-x-u)%q
    return z,(t*(x-z)-y)%q
P=None
for bit in bin(lam)[2:]:
    P=add(P,P)
    if bit=='1':P=add(P,(1,2))
assert P[1]==2
for label,x in [('a',a),('b',b),('c',c),('B',(b<<320)//r),('C',(c<<320)//r),('beta',P[0]),('betaMont',(P[0]<<256)%q)]:
    print(label,x,[hex((x>>(64*i))%(1<<64)) for i in range(4)])
