# Maximal gaps in Bhattacharjee's correction of Wu's Conjecture 6 on least prime factors

Haobo Ma and Wenlin Zhang, 19 December 2026. CC BY 4.0.

## Build the note

Run `tectonic note.tex` with Tectonic 0.17.0. Alternatively run
`pdflatex note.tex` twice with Latin Modern and the standard AMS packages.
The bibliography is part of the LaTeX source.

## Check the arithmetic

Use Rust 1.70 or later. No external crates are needed.

```sh
rustc --edition 2021 verify.rs -o verify
./verify
```

For each of the 353 odd primes through 2383 the program starts at k = 2
and iterates x -> x^4 modulo p until a state repeats. A hit means
4x + 3 is zero modulo p. The program checks all 17,568 distinct pairs
(p, x) and compares the ten nonempty rows with Lemma 2. It then intersects
each relevant row with the progressions in Wu's seven conjectures. For
k = un + v and a row of modulus d, the period in n is d / gcd(u,d).

A second calculation uses the exponent 2^k modulo p-1 and the index
modulo the predicted period for each prime (1 for the empty rows).
Starting at k = 2 it visits all 18,843 distinct states up to repetition
and tests divisibility directly by repeated doubling. A state determines
both the predicted and calculated answers and the next state. The two
methods agree at every state.

The checker also tests every integer from 5763867 through 5764232,
including both endpoints, for the sharp gap. It checks the larger
progression 100m+68 in Corollary 6 and verifies that 2^(2^p) differs
from 1 modulo each listed prime p, as implied by Corollary 7.

The remaining checks cover the modular identities at k = 3486, the
examples in Theorem 1, and the counts for Corollary 3. The expected
last two lines are

```text
a(3486) = 1759, a(5950) = 2203
Relative density of exceptions = 12523/672403
```

The [Lean theorem result](https://github.com/the-omega-institute/trureturing/blob/2d36357927d1d19934b649ad58ed6e28bddf58e2/D5/S3/Arith/Primes/WuA248802ConjectureSixRefutation.lean) refutes
[Wu's Conjecture 6](https://github.com/oeis/oeisdata/blob/2bafebc3c27a4bc629b56b124ed2b4407b85e6ad/seq/A248/A248802.seq#L6-L25) by the bound
a(3486) <= 1759. The [Anaxia Research Lean source](https://github.com/anaxia-research/a248802-least-prime-factors/blob/b6cd80c1b1795b687072cd9dd298276cd59162ed/A248802/Main.lean#L138-L170)
gives the two exact counterexamples and the sufficiency of the six exclusions.
The exact minima follow from the finite table. The spacing and frequency
statements follow from the written proofs.

Bhattacharjee's [classification](https://doi.org/10.20944/preprints202612.0981.v2)
settles all seven predictions. Anaxia Research formalizes Conjectures 1–4
and 7 and the counterexamples to 5 and 6.

Run python3 gaps.py with Python 3.9 or later and assertions enabled.
It lists the allowable offsets for the ten permutations, reconstructs all
48 starts by the Chinese remainder theorem and compares the list with
a separate traversal of both progressions over a full period, including
the final gap across the boundary. It counts 4,207,728 exceptions and
checks the conditional density against Proposition 3.
