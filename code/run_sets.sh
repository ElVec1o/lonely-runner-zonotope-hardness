#!/bin/bash
# usage: run_sets.sh BIN K set1 set2 ...   (each set like 3,4,5,6); prints each result line
BIN=$1; K=$2; shift 2; for s in "$@"; do $BIN set $s $K; done
