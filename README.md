# Approximating the covering radius of lonely-runner zonotopes is Pi_2-hard in the weak sense

Author: Vico Bonfioli (GitHub: ElVec1o). Version 1.0.0 (2026-12-23). Not peer reviewed; no human expert has read this paper.
Licence: code Apache-2.0, paper and text CC-BY-4.0 (see `LICENSE.md`).

## What this is

Paper P3: a short paper of 10 pages, `paper/paper.pdf` (source `paper/paper.tex`).

For positive integers V = {v_1,...,v_n} let ML_forall(V) = min over starting positions s of max over t of min over i of the distance from t v_i + s_i to the nearest integer. The quantity 1/2 - ML_forall(V) is half the covering radius of the lattice zonotope of the shifted Lonely Runner Conjecture. The paper shows that the covering radii of a class of lattice zonotopes are, up to exponentially small error, values of ML_forall of explicit speed sets, and deduces from the sup-norm case of a theorem of Haviv and Regev (which rests on the Pi_2-hardness of Z_3-group-colouring of Kral and Nejedly) that approximating 1/2 - ML_forall(V) within any factor below 3/2 is Pi_2-hard. The hardness is weak (speeds of exponential size); membership in Pi_2 is only sketched. Nothing is formalised in a proof assistant.

## Summary

1. Universality: for an integer matrix B with nonzero, pairwise distinct-up-to-sign rows, the d-dimensional shifted value with coefficient matrix B is approximated within c_B/N by ML_forall of explicit speeds v_i = |sum_k b_ik N^(k-1)| with one-dimensional time.
2. The lattice zonotopes covered are exactly those whose Gale dual has no zero row and no two rows equal up to sign.
3. From the l_infinity case of the Haviv-Regev theorem (with an explicit basis derived in the paper): approximating the covering radius 1 - 2 ML_forall(V) of Z_V within any factor gamma < 3/2 is Pi_2-hard under polynomial-time many-one reductions.
4. Weak hardness: speeds of magnitude about N^(c-1), polynomial bit length. Pi_2-hardness, not completeness; membership is only sketched.
5. The paper relies on the Haviv-Regev theorem and, through it, on the Pi_2-hardness of Z_3-group-colouring (Kral and Nejedly) as black boxes.

## Structure

- `paper/` : `paper.tex` and `paper.pdf` (10 pages).
- `scripts/set_release_date.sh` (release bookkeeping), `SHA256SUMS`, `CHANGES.txt` (what this repository contains and how it was assembled).

## Relation to other deposits (DOI chain)

- This repository, version 1.0.0: version DOI 10.5281/zenodo.25553524 (concept DOI 10.5281/zenodo.25553523).
- The results of the Lonely Runner programme used by the paper (identifiers of `RESULTS.md`, theorems and checks) are in the archive
  "Deciding loneliness is NP-complete: papers, Lean 4 sources and exact checks", version 1.2.1, version DOI 10.5281/zenodo.25549988
  (concept DOI 10.5281/zenodo.25525017), repository https://github.com/ElVec1o/lonely-runner-np-complete. The paper cites the archive only for the related fixed-configuration problem; it uses no result of the archive.

## AI assistance

The theory and the text were produced with the assistance of Anthropic's Claude models: AI-assisted theory, independent AI referee runs
with exact-arithmetic code, and AI-written code. No AI system is an author. No human expert has read the paper. The author, Vico Bonfioli,
directed the work, selected the results and takes responsibility for the text.

## Limitations

Weak hardness only (a pseudo-polynomial regime is not excluded). Pi_2-hardness is proved, not Pi_2-completeness. The gap is multiplicative in the covering radius and only additive and inverse-polynomial for ML_forall itself. Only the sup norm is treated. The proof depends on two published results used as black boxes; the Kral-Nejedly paper was not read. Nothing is formalised in Lean or any proof assistant: the proofs were checked by hand and, for constants, by exact computation. The paper says nothing about the truth of the shifted or the original Lonely Runner Conjecture. The paper is not peer reviewed.
