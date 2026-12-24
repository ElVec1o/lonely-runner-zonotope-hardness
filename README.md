# Approximating the covering radius of lonely-runner zonotopes is Pi_2-complete in the weak sense

Author: Vico Bonfioli (GitHub: ElVec1o). Version 1.1.0 (2026-12-24). Not peer reviewed; no human expert has read this paper.
Licence: code Apache-2.0, paper and text CC-BY-4.0 (see `LICENSE.md`).

## What this is

Paper P3: a short paper of 14 pages, `paper/paper.pdf` (source `paper/paper.tex`).

For positive integers V = {v_1,...,v_n} let ML_forall(V) = min over starting positions s of max over t of min over i of the distance from t v_i + s_i to the nearest integer. The quantity 1/2 - ML_forall(V) is half the covering radius of the lattice zonotope of the shifted Lonely Runner Conjecture. The paper shows that the covering radii of a class of lattice zonotopes are, up to exponentially small error, values of ML_forall of explicit speed sets, and deduces from the sup-norm case of a theorem of Haviv and Regev (which rests on the Pi_2-hardness of Z_3-group-colouring of Kral and Nejedly) that approximating 1/2 - ML_forall(V) within any factor below 3/2 is Pi_2-hard. The hardness is weak (speeds of exponential size). Version 1.1.0 also proves that the decision problem ML_forall(V) >= delta lies in Pi_2 for speeds in binary, by an arrangement argument on open cells with witness size from Schrijver's vertex-complexity bound (for general lattice zonotopes this uses in addition the standard fact that a chirotope determines the covectors), so that the gap problem, the exact decision problem and the approximation of the covering radius are Pi_2-complete in the weak sense, modulo the imported hardness theorem; with speeds in unary the problem is in coNP. That the covering radius problem is in Pi_2 is the standard pattern for lattices (Guruswami, Micciancio and Regev); the content here is the witness-size argument in this setting. Nothing is formalised in a proof assistant.

## Summary

1. Universality: for an integer matrix B with nonzero, pairwise distinct-up-to-sign rows, the d-dimensional shifted value with coefficient matrix B is approximated within c_B/N by ML_forall of explicit speeds v_i = |sum_k b_ik N^(k-1)| with one-dimensional time.
2. The lattice zonotopes covered are exactly those whose Gale dual has no zero row and no two rows equal up to sign.
3. From the l_infinity case of the Haviv-Regev theorem (with an explicit basis derived in the paper): approximating the covering radius 1 - 2 ML_forall(V) of Z_V within any factor gamma < 3/2 is Pi_2-hard under polynomial-time many-one reductions.
4. Weak hardness: speeds of magnitude about N^(c-1), polynomial bit length.
5. Membership (new in 1.1.0): for speeds in binary, "ML_forall(V) >= delta?" is in Pi_2 (open cells of an endpoint arrangement; witness size from Schrijver's Theorem 10.2), and the same for lattice zonotopes of any dimension modulo the standard fact that the chirotope determines the covectors. Hence the gap problem, the exact language and the approximation of the covering radius are Pi_2-complete in the weak sense, modulo the imported hardness theorem; with speeds in unary the language is in coNP. The Pi_2 pattern for covering radii is standard (Guruswami-Micciancio-Regev); the witness-size argument in this setting is what is added.
6. The hardness relies on the Haviv-Regev theorem and, through it, on the Pi_2-hardness of Z_3-group-colouring (Kral and Nejedly) as black boxes.

## Structure

- `paper/` : `paper.tex` and `paper.pdf` (14 pages).
- `code/` : `testc.rs` (exact evaluation of ML_forall for small speed sets: certified branch and bound, vertex enumeration, rational grid), driver scripts, outputs, and `code/README.md` with the exact commands, the table of the 126 sets and the controls.
- `scripts/set_release_date.sh` (release bookkeeping), `SHA256SUMS`, `CHANGES.txt` (what this repository contains and how it was assembled).

## Relation to other deposits (DOI chain)

- This repository, version 1.1.0: the version DOI is recorded in a follow-up commit after the Zenodo record exists (concept DOI 10.5281/zenodo.25553523, valid for all versions). Version 1.0.0: version DOI 10.5281/zenodo.25553524.
- The results of the Lonely Runner programme used by the paper (identifiers of `RESULTS.md`, theorems and checks) are in the archive
  "Deciding loneliness is NP-complete: papers, Lean 4 sources and exact checks", version 1.2.1, version DOI 10.5281/zenodo.25549988
  (concept DOI 10.5281/zenodo.25525017), repository https://github.com/ElVec1o/lonely-runner-np-complete. The paper cites the archive only for the related fixed-configuration problem; it uses no result of the archive.

## AI assistance

The theory and the text were produced with the assistance of Anthropic's Claude models: AI-assisted theory, independent AI referee runs
with exact-arithmetic code, and AI-written code. No AI system is an author. No human expert has read the paper. The author, Vico Bonfioli,
directed the work, selected the results and takes responsibility for the text.

## Limitations

Hardness is weak only (a pseudo-polynomial regime is not excluded; for speeds in unary the problem is in coNP, so it is not Pi_2-hard there unless Pi_2 is contained in coNP). The completeness statements are relative to two imports: the hardness theorem of Haviv and Regev (through Kral and Nejedly, whose paper was not read), and, for lattice zonotopes of arbitrary dimension, the oriented-matroid fact that a chirotope determines the covectors. The gap is multiplicative in the covering radius and only additive and inverse-polynomial for ML_forall itself. Only the sup norm is treated. Version 1.0.0 sketched membership using a claim that the minimiser of ML(V;.) is at a vertex of an explicit arrangement; this claim is withdrawn (exact computations for 13 of 126 small sets do not support it), and nothing in 1.1.0 uses it. The computed values of the paper are reproduced by `code/testc.rs`; the program is not formally verified. Nothing is formalised in Lean or any proof assistant: the proofs were checked by hand and by independent AI referees, and constants by exact computation. The paper says nothing about the truth of the shifted or the original Lonely Runner Conjecture. The paper is not peer reviewed; no human expert has read it.
