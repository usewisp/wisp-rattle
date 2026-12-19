"""Integer model using the checked-in parameter words."""
from parameters import ROOT, ROUNDS, P
from functools import cache
import re


@cache
def coefficients(t):
    src = (ROOT / 'poseidon/src/params.rt').read_text()
    table = src.split(f'pub static T{t}:')[1].split('];')[0]
    words = [int(v, 16) for v in re.findall(r'0x[0-9a-f]+', table)]
    inv = pow(2**256, -1, P)
    return [sum(words[i+j] << (64*j) for j in range(4))*inv % P
            for i in range(0, len(words), 4)]


def apply(a, x):
    return [sum(u*v for u, v in zip(row, x, strict=True)) % P for row in a]


def hash_fields(*inputs):
    state = [0, *inputs]
    t = len(state)
    rounds = 8 + ROUNDS[t]
    data = coefficients(t)
    start = rounds*t
    matrix = [data[i:i+t] for i in range(start, start+t*t, t)]
    for r in range(rounds):
        state = apply(matrix, [
            pow(x + data[r*t+j], 5 if j == 0 or r < 4 or r >= rounds-4 else 1, P)
            for j, x in enumerate(state)
        ])
    return state[0]
