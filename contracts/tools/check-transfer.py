"""Check the low byte of the root with the integer dense permutation."""
import subprocess

from dense import hash_fields
from parameters import ROOT


def expected():
    node = hash_fields(11, 22, 33, 44)
    for i in range(26):
        node = hash_fields(7, node) if (33 >> i) & 1 else hash_fields(node, 7)
    return node % 256


if __name__ == '__main__':
    byte = expected()
    code = subprocess.run([ROOT / 'bazel-bin/transfer/transfer']).returncode
    print(f'expected {byte}, process returned {code}')
    if code != byte:
        raise SystemExit(1)
