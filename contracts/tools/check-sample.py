"""Compute the constant coefficient using integer complex arithmetic."""
import subprocess

q = 21888242871839275222246405745257275088696311157297823662689037894645226208583
r = 21888242871839275222246405745257275088548364400416034343698204186575808495617
w = pow(5, (r-1)//4, r)
y = (3 + 5*w + 7*w**2 + 11*w**3) % r

# The line has only powers 0, 1 and 3. In its square only the
# constant and degree six terms contribute to the constant.
u, v = 1 + 2j, 3 + 4j
a = 2*v*7
c = 3*u**3 - 2*v**2
x = int((a*a + (9+1j)*c*c).real) % q
d = abs(((2**64 + 2**63) >> 62) - 8)
expected = (pow(3, -1, q) + d + x + y) % 256
actual = subprocess.run(['bazel-bin/sample/sample']).returncode
print(f'expected {expected}, process returned {actual}')
if actual != expected:
    raise SystemExit(1)
