"""Print the literals used in fq.rs, fr.rs and ntt.rs."""
def limbs(x):
    return '[' + ', '.join(f'0x{x >> (64*i) & (2**64-1):016x}' for i in range(4)) + ']'

q = 21888242871839275222246405745257275088696311157297823662689037894645226208583
r = 21888242871839275222246405745257275088548364400416034343698204186575808495617
for name,p in [('Fq',q),('Fr',r)]:
    print(f'prime_field!({name}, {limbs(p)}, {hex(-pow(p,-1,2**64) % 2**64)}, {limbs(2**256 % p)}, {limbs(2**512 % p)});')
print(limbs((r-1)>>28))
