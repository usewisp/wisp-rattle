"""Check the affine maps in optimized/specs/Lemmas/Simulation.antt by their coefficients."""
from dense import apply, coefficients
from parameters import ROOT, ROUNDS, P
import sys


def product(a, b):
    return [list(row) for row in zip(*(apply(a, col) for col in zip(*b)))]


def add(x, y):
    return [(u+v) % P for u, v in zip(x, y, strict=True)]


def check(t, n):
    data = coefficients(t)
    matrix = (8+n)*t
    k = matrix+t*t
    pre = k+t+n
    rows = pre+t*t
    def square(start):
        return [data[i:i+t] for i in range(start, start+t*t, t)]
    def constants(r):
        return data[(4+r)*t:(5+r)*t]

    # The state at r is D_r (x + C_{4+r}) + b_r. At n only C remains.
    identity = [[int(i == j) for j in range(t)] for i in range(t)]
    dense = square(matrix)
    d, b = identity, [0]*t
    def block():
        return [x for i in range(1, t) for x in [b[i], *d[i][1:]]]
    blocks = [block()]
    for r in reversed(range(n)):
        a = product(d, dense)
        offset = add(apply(d, constants(r+1)), b)
        start = rows+r*(2*t-1)
        s = [data[start:start+t]] + [[data[start+t+i-1]] + identity[i][1:]
                                     for i in range(1, t)]
        # S D_r = D_{r+1} M. S has identity lower block.
        d = [identity[0]] + [[0]+row[1:] for row in a[1:]]
        assert product(s, d) == a
        key = data[k+t+r]
        b = [0] + [(offset[i]-s[i][0]*key) % P for i in range(1, t)]
        assert apply(s, [key]+b[1:]) == offset
        blocks.append(block())
    assert square(pre) == product(d, dense)
    assert apply(square(pre), data[k:k+t]) == add(apply(d, constants(0)), b)
    print(f'width {t}, {n} linear and offset identities, entry and exit checked')
    return blocks[::-1]


if __name__ == '__main__':
    lines = ["-- See tools/check-sparse.py --write. Each row starts with its offset.",
             "from Prim.Native.Nat use ℕ", "from std.List use List, [], ◌∷◌"]
    for width, count in ROUNDS.items():
        lines.extend(["", f"abbrev pub w{width} : List ℕ", f"w{width} ="])
        for block in check(width, count):
            lines.extend(f"    {x} ∷" for x in block)
        lines.append("    []")
    data = "\n".join(lines) + "\n"
    dest = ROOT / "optimized/specs/Lemmas/Witness.antt"
    if sys.argv[1:] == ["--write"]:
        dest.write_text(data)
    else:
        assert dest.read_text() == data
