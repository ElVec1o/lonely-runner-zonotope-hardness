#!/bin/bash
# usage: run_snap.sh BIN n K DMAX   (all n-subsets of 1..8)
BIN=$1; n=$2; K=$3; DM=$4
if [ $n = 3 ]; then for a in 1 2 3 4 5 6; do for b in $(seq $((a+1)) 7); do for c in $(seq $((b+1)) 8); do $BIN snap $a,$b,$c $K $DM; done; done; done
else for a in 1 2 3 4 5; do for b in $(seq $((a+1)) 6); do for c in $(seq $((b+1)) 7); do for d in $(seq $((c+1)) 8); do $BIN snap $a,$b,$c,$d $K $DM; done; done; done; done; fi
