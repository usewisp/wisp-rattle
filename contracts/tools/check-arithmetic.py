"""Independent affine doubling and direct polynomial evaluation."""
import subprocess
q = 21888242871839275222246405745257275088696311157297823662689037894645226208583
r = 21888242871839275222246405745257275088548364400416034343698204186575808495617
slope = 3 * pow(4, -1, q)
x = (slope**2 - 2) % q
w = pow(5, (r-1)//4, r)
y = (3 + 5*w + 7*w**2 + 11*w**3) % r
expected = (x+y) % 256
actual = subprocess.run(['bazel-bin/arithmetic/arithmetic']).returncode
print(f'expected {expected}, process returned {actual}')
if actual != expected:
    raise SystemExit(1)
