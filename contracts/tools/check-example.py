"""Compute the expected exit byte independently with integer arithmetic."""
import re
import subprocess

from parameters import ROOT, P

def hash_pair(x, y):
    source = (ROOT / "poseidon/src/params.rt").read_text()
    table = source.split("pub static T3:")[1].split("];")[0]
    words = [int(s, 16) for s in re.findall(r"0x[0-9a-f]+", table)]
    inverse = pow(2**256, -1, P)
    constants = []
    for i in range(0, len(words), 4):
        raw = sum(words[i+j] << (64*j) for j in range(4))
        constants.append(raw * inverse % P)

    state = [0, x, y]
    matrix = constants[65*3:65*3+9]
    for r in range(65):
        for j in range(3):
            exponent = 5 if j == 0 or r < 4 or r >= 61 else 1
            state[j] = pow(state[j] + constants[3*r+j], exponent, P)
        state = [sum(a*b for a, b in zip(state, matrix[i:i+3])) % P
                 for i in (0, 3, 6)]
    return state[0]


if __name__ == "__main__":
    expected = hash_pair(59, 0) % 256
    code = subprocess.run([ROOT / "bazel-bin/example/example"]).returncode
    print(f"expected {expected}, process returned {code}")
    if code != expected:
        raise SystemExit(1)
