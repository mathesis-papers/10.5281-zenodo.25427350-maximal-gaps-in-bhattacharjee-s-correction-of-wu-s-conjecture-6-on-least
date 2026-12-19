"""Maximum gaps in the exceptions to Wu's Conjecture 6. Python 3.9+."""
from itertools import permutations
from math import lcm
from heapq import merge
from fractions import Fraction

moduli = (5, 21, 29, 69)
residues = (3, 6, 3, 25)
period = lcm(*moduli, 73, 183)
assert period == 311865855


def crt(conditions):
    x, step = 0, 1
    for d, r in conditions:
        new_step = lcm(step, d)
        x, = (v for v in range(x, new_step, step) if v % d == r % d)
        step = new_step
    assert step == period
    return x


def by_positions():
    starts = []
    for pos in permutations(range(1, 5)):
        if (pos[3] - pos[1]) % 3 != 1:
            continue
        offsets = []
        constraints = [(d, r-73*i) for d, r, i in zip(moduli, residues, pos)]
        for t in range(1, 184):
            if (t-pos[1]) % 3:
                continue
            if all(any((s-73*i) % d == 0 for d, i in zip(moduli, pos))
                   for s in range(t, 365, 183)):
                starts.append(crt(constraints + [(73, 6), (183, 135-t)]))
                offsets.append(t)
        print(pos, offsets)
    return sorted(starts)


def direct():
    # Use the original k-progressions, testing the union before restrictions.
    last = first = None
    starts = []
    count = 0
    for n in merge(range(6, period, 73), range(135, period, 183)):
        if n == last:
            continue
        k = 44*n+10
        if k%10 == 2 or k%36 == 16 or k%84 == 22 or k%58 == 26 or k%138 == 6:
            continue
        assert k%292 == 274 or k%366 == 94
        if first is None:
            first = n
        else:
            assert n-last <= 365
            if n-last == 365:
                starts.append(last)
        count += 1
        last = n
    assert first == 79 and first+period-last <= 365
    if first+period-last == 365:
        starts.append(last)
    density = Fraction(count, period) / Fraction(2416, 3335)
    assert density == 1-44*Fraction(527904,32671661)/Fraction(2416,3335)
    assert density == Fraction(12523, 672403)
    print(count, "exceptions in period", period)
    return starts


if __name__ == "__main__":
    starts = by_positions()
    assert len(starts) == len(set(starts)) == 48
    assert starts == direct() and 5763867 in starts
    print(len(starts), "gaps of length 365, first starts at", starts[0])
