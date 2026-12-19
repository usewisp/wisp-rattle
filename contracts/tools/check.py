"""Independent integer checks. No Rattle or AnTT code runs here."""
import re
from parameters import ROOT, P, ROUNDS, render

B = 1 << 64
MASK = B - 1
R = B ** 4
RI = pow(R, -1, P)
VECTORS = ROOT.parent / 'poseidon/tests'


def limbs(values):
    return sum(w << (64*j) for j, w in enumerate(values))


def field_checks():
    src = (ROOT / 'field/src/lib.rt').read_text()
    specs = (ROOT / 'field/specs/Lib.antt').read_text()
    assert f'p = {P}\n' in specs and f'ri = {RI}\n' in specs
    for name, expected in [('P', P), ('R2', R*R % P)]:
        value = src.split(f'const {name}: Words = Words(')[1].split(');')[0]
        assert limbs([int(s, 16) for s in value.split(',') if s.strip()]) == expected
    inv = int(re.search(r'NEG_INV: u64 = (0x\w+);', src)[1], 16)
    assert (inv * P + 1) % B == 0

    def mont(a, b):
        t = q = 0
        for i in range(4):
            digit = (b >> (64*i)) & MASK
            carry = correction = new = 0
            for j in range(4):
                x = ((a >> (64*j)) & MASK) * digit + ((t >> (64*j)) & MASK) + carry
                if not j:
                    m = (x * inv) & MASK
                y = (x & MASK) + m * ((P >> (64*j)) & MASK) + correction
                assert x < B*B and y < B*B
                carry, correction = x // B, y // B
                if j:
                    new += (y & MASK) << (64*(j-1))
                else:
                    assert y % B == 0
            assert carry + correction < B
            new += (carry + correction) << 192
            assert new < 2*P and B*new == t + a*digit + P*m
            t, q = new, q + (m << (64*i))
        assert R*t == a*b + P*q
        return t - P if t >= P else t

    for z in [0, 1, P-1, P, P+1, R-1]:
        assert mont(mont(R*R % P, z), 1) == z % P
        assert mont(P-1, z) == (P-1)*z*RI % P
    rows = (VECTORS / 'field.txt').read_text().splitlines()
    for line in rows:
        x, y, s, d, m, _, raw = line.split()
        a, b = (mont(R*R % P, int(v)) for v in (x, y))
        assert mont(a, 1) == int(raw, 16) == int(x)
        assert mont((a+b) % P, 1) == int(s)
        assert mont((a+P-b) % P, 1) == int(d)
        assert mont(mont(a, b), 1) == int(m)
    print(f'field {len(rows)} vectors and 6 boundaries')


def permutations():
    src = (ROOT / 'poseidon/src/params.rt').read_text()
    assert src == render()
    for t, n in ROUNDS.items():
        table = src.split(f'pub static T{t}:')[1].split('];')[0]
        words = [int(v, 16) for v in re.findall(r'0x[0-9a-f]+', table)]
        coeff = [limbs(words[i:i+4])*RI % P for i in range(0, len(words), 4)]
        matrix = (8+n)*t
        k = matrix + t*t
        pre = k+t+n
        rows = pre+t*t
        assert rows + n*(2*t-1) == len(coeff)

        def dot(xs, base):
            return sum(x*coeff[base+j] for j, x in enumerate(xs)) % P

        def mix(xs, base):
            return [dot(xs, base+i*t) for i in range(t)]

        def plain(xs):
            for r in range(8+n):
                v = [(x+coeff[r*t+j]) % P for j, x in enumerate(xs)]
                xs = mix([pow(x, 5, P) if j == 0 or r < 4 or r >= 4+n else x
                          for j, x in enumerate(v)], matrix)
            return xs

        def sparse(xs):
            for r in range(4):
                v = [pow(x+coeff[r*t+j], 5, P) for j, x in enumerate(xs)]
                if r == 3:
                    v = [(x+coeff[k+j]) % P for j, x in enumerate(v)]
                xs = mix(v, pre if r == 3 else matrix)
            for r in range(n):
                s = rows + r*(2*t-1)
                a = (pow(xs[0], 5, P)+coeff[k+t+r]) % P
                xs = [dot([a]+xs[1:], s)] + [(xs[j]+a*coeff[s+t+j-1]) % P for j in range(1, t)]
            for r in range(4):
                xs = mix([pow(x+(coeff[(4+n+r)*t+j] if r else 0), 5, P)
                          for j, x in enumerate(xs)], matrix)
            return xs

        count = 0
        with (VECTORS / 'poseidon.txt').open() as vectors:
            for line in vectors:
                values = line.split()
                if len(values) != t:
                    continue
                xs = [0] + list(map(int, values[:-1]))
                dense = plain(xs)
                assert dense == sparse(xs) and dense[0] == int(values[-1])
                count += 1
                if count == 32:
                    break
        assert count == 32
        assert plain([P-1]*t) == sparse([P-1]*t)
        print(f'width {t} {count} vectors and nonzero capacity')
        if t == 3:
            xs = [0, 1, 2]
            for _ in range(1000):
                xs = sparse(xs)
            print('poseidon_bench', xs[0] & MASK)


def buyback_checks():
    # Check the workload itself against the supplied source, including the shifts.
    driver = (ROOT / 'buyback/src/main.rt').read_text()
    original = (ROOT.parents[1] / 'crates/buyback/src/bin/bench.rs').read_text()
    assert driver[driver.index('fn next'):].replace('#[unconfined]\n', '') == original[original.index('fn next'):]
    for x in [0, 1, 99, 100, MASK//30, MASK]:
        if x*30 < B:
            assert x*30//100 == x*3//10 <= x
        assert x*9900//10000 == x*99//100 <= x
    for spend in [0, 19_999_999, 20_000_000, 20_000_001, 999_999_999, 10**9, MASK]:
        for pool in [0, 1_999_999_999, 2*10**9, 2*10**9+1, 10**11-1, 10**11, MASK]:
            capped = spend if spend < 10**9 else 10**9
            impact = pool*100//10000
            size = capped if capped < impact else impact
            result = 0 if size < 20_000_000 else size
            expected = min(spend, 10**9, pool//100)
            assert result == (0 if expected < 20_000_000 else expected)
            assert result <= spend and result <= 10**9 and result*10000 <= pool*100
            assert result == 0 or 20_000_000 <= result


def buyback(n):
    s, checksum = 0x9E3779B97F4A7C15, 0
    def word():
        nonlocal s
        s ^= s << 13 & MASK
        s ^= s >> 7
        s ^= s << 17 & MASK
        return s
    for _ in range(n):
        fee, spend, pool, quoted = word() >> 14, word() >> 30, word() >> 20, word() >> 14
        size = min(spend, 1_000_000_000, pool // 100)
        checksum += fee*3//10 + (size if size >= 20_000_000 else 0) + quoted*99//100
    print('buyback_bench', n, checksum & MASK)


if __name__ == '__main__':
    field_checks()
    x = 3
    for _ in range(100_000):
        x = ((x+17)**2*17+17) % P
    print('field_bench', x & MASK)
    permutations()
    buyback_checks()
    buyback(1000)
    buyback(10_000_000)
