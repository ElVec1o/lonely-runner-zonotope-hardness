# Exact values of ML_forall(V) for small speed sets (`testc.rs`)

This directory ships the program that reproduces the computed values quoted in the paper (`paper/paper.tex`, Remark "An example", Remark "The minimiser of ML(V;.) is not claimed to be a vertex", Section "Checks"). Nothing proved in the paper depends on it. The program was written independently of the original computation behind version 1.0.0 of the paper, whose code was not kept; it reproduced the values of that version with certified brackets of width about 1e-4 or less. Licence: Apache-2.0 (see `../LICENSE.md`).

## What it computes

For positive integer speeds V = (v_1,...,v_n) and starting positions s, ML(V;s) = max_t min_i ||t v_i + s_i||, and ML_forall(V) = min_s ML(V;s). With s_1 = 0 without loss of generality (translating t shifts s by tau v). Three methods, all in exact integer arithmetic (`u64`, `i128` for products) for the evaluation of ML(V;s) at rational s = p/D:

* **ML(V;s)** exactly: the maximum is attained at one of the candidate times t = (kD - p_i - p_j)/(D (v_i + v_j)), k = 0..v_i+v_j-1, i <= j (peaks, and crossings of an increasing and a decreasing branch).
* **M1, certified branch and bound** over s in [0,1)^(n-1): ML(V;.) is 1-Lipschitz in the sup norm, so a box of radius r centred at c has lower bound ML(V;c) - r. Depth 13 for n = 3, depth 9 for n = 4 (depth 16 for n = 2). Gives a bracket [lb, ub] for ML_forall(V), with ub attained at an explicit rational s. "Certified" means: certified if the program is correct; it passed the controls below but is not formally verified.
* **M2, vertex enumeration** of the arrangement of hyperplanes A.s = beta mod 1 (beta in {0, 1/2}), A obtained by eliminating t between two of the equations v_i t + s_i in Z/2 and (v_i +- v_j) t + s_i +- s_j in Z (the family described in version 1.0.0 of the paper); all (n-1)-subsets, exact rational vertices, ML evaluated exactly. Restricted to the region left open by M1 (boxes grouped at scale 2^-6), because a global enumeration for n = 4 was too slow.
* **M3, rational grid**: ML evaluated exactly at all s = p/D with D <= DMAX inside the same region (`snap` mode).

## Build and commands

```
rustc -O -o testc testc.rs          # one unused-assignment warning (harmless)
./testc ctrl                         # controls (below)
./testc set 1,4,5 13                 # one set: M1 (depth 13) + M2.  Use depth 13 for n=3 and 9 for n=4
./testc snap 1,2,4 13 7              # M3 for one set: depth 13, all D <= 7
./testc all                          # all 126 sets {3,4-subsets of 1..8}: M1 + M2 (n=3 depth 13, n=4 depth 9)
bash run_sets.sh ./testc 9 3,4,6,7 2,4,5,8     # a list of sets at depth 9 (used for remaining 4-subsets)
bash run_snap.sh ./testc 3 13 300    # M3 for all 56 triples, D <= 300
bash run_snap.sh ./testc 4 9 60      # M3 for all 70 quadruples, D <= 60
```

Run time: from under a second (n = 3) to about half a minute (n = 4, on a loaded machine) per set in a release build; memory below 60 MB.

## Controls (output in `results/C_ctrl.out`)

* V = (1,2,3): M2 = 1/4, bracket [0.249954, 0.250015]; V = (1,2,3,4): M2 = 1/5, bracket [0.199609, 0.200098]; both equal the expected values 1/4 and 1/5.
* Two-speed formula ML_forall({a,b}) = 1/2 - gcd(a,b)/(2(a+b)) on all 66 pairs 1 <= a < b <= 12: 0 mismatches (M2 and M1 bracket).
* In the original run (not part of the shipped code): 3000 random s = 0 vectors against the separate routine `ml_standard` (0 mismatches), the shifted instance [1,2,3,4,5], s = (0,46,38,47,72)/94 giving 15/94, and 300 random shifted instances against an independent exact rational t-grid (0 mismatches).

## The three values quoted in Remark "An example" (`results/C_pi9.out`)

V = {1, N, N+1}; upper bounds are ML(V;s) at s = (0, 1/2, 1/2), lower bounds are the branch-and-bound bracket (depth 13):

| N | V | ML_forall <= | certified lower bound | width |
|---|---|---|---|---|
| 4 | (1,4,5) | 5/18 = 0.277778 | 0.277724 | 5.4e-5 |
| 7 | (1,7,8) | 3/10 = 0.300000 | 0.299943 | 5.7e-5 |
| 10 | (1,10,11) | 13/42 = 0.309524 | 0.309466 | 5.8e-5 |

All three lie inside the interval 1/3 - 1/N <= ML_forall <= 1/3 proved in the paper. Equality with the upper bounds is not claimed.

## The 126 sets and the 13 sets where the vertex list was incomplete

`results/table_126_sets.tsv`: for each of the 56 triples and 70 quadruples of {1,...,8}: certified lower bound, M2 value (least value over the vertices of the pair-elimination arrangement in the open region), M3 value (least value over rational grid points s = p/D, D <= 300 for n = 3, D <= 60 for n = 4, in the same region) and its D, the branch-and-bound upper bound, and a flag. Raw outputs: `results/C_ALL_MERGED.out` (M1 + M2), `results/C_SNAP_MERGED.out` (M3), summaries `results/C_summary_table.txt`, `results/C_snap_table.txt`.

Findings (data only):

* No M2 or M3 value lies below any certified lower bound; no value exceeds the branch-and-bound upper bound.
* In 112 sets M2 = M3. In one set, (3,4,6,7), M3 = 797/3072 is slightly larger than M2 = 7/27 (the grid does not contain the vertex).
* In 13 sets M3 is strictly smaller than M2, so the minimiser is not at a vertex of the pair-elimination arrangement as implemented here (either that list of hyperplanes is incomplete or this implementation of it has a defect; not decided). Each M3 value lies inside its certified bracket:

| V | M2 (vertex) | M3 (grid) | at D |
|---|---|---|---|
| (1,2,4) | 3511/12288 | 2/7 | 7, s = (0,1,3)/7 |
| (2,4,8) | 3511/12288 | 2/7 | 7 (= 2 x (1,2,4)) |
| (1,2,7) | 39893/131072 | 7/23 | 23 |
| (2,4,5) | 46567/147456 | 6/19 | 19 |
| (2,4,7) | 5243/16384 | 8/25 | 25 |
| (1,5,8) | 48689/147456 | 35/106 | 106 |
| (2,5,6) | 11343/32768 | 9/26 | 52 |
| (4,6,7) | 77041/212992 | 17/47 | 47 |
| (1,3,5,7) | 1223/5120 | 21/88 | 44 |
| (1,3,6,7) | 1983/8192 | 15/62 | 31 |
| (1,4,6,8) | 277/1024 | 10/37 | 37 |
| (2,4,5,8) | 143/512 | 12/43 | 43 |
| (2,5,6,8) | 3611/13312 | 16/59 | 59 |

(`D` is the denominator at which the grid search first met the value; see `results/C_snap_table.txt`.)

## Limits

Values called exact are attained at an explicit rational s (so ML_forall <= value), with a certified lower bound within 6.1e-5 (n = 3) or 9.8e-4 (n = 4) of it; a rigorous equality for every set would need a denominator bound or a global complete enumeration, which was not done. Global M2 enumeration for n = 4 and speed sets with n = 5 were not done. The program is not formally verified.
