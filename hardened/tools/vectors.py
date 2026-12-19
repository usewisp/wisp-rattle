"""Fixed corpus for native arithmetic checks. Each pair has one Fr and one Fq row."""
import random
import sys

rng = random.Random(724539)
primes = (21888242871839275222246405745257275088548364400416034343698204186575808495617,
          21888242871839275222246405745257275088696311157297823662689037894645226208583)
for i in range(8192):
    for p in primes:
        x = (0, 1, p-1, (1<<192)-1)[i] if i < 4 else rng.randrange(p)
        y = rng.randrange(p)
        for v in (x, y, x+y, x-y, x*y, x*x, pow(x, -1, p) if x else 0):
            sys.stdout.buffer.write((v % p).to_bytes(32, "little"))
