#!/bin/bash
B=/tmp/claude-1000/s/914100077804/scratchpad/bench
export CARGO_BUILD_TARGET=x86_64-unknown-linux-gnu
for k in 3 4 2; do
  cd $B/stir/triton-autoresearch/harness && LOG2_K=$k cargo run --release -- measure ram-k$k > $B/ram-k$k.log 2>&1
  mkdir -p $B/prof-ram-k$((1<<k)); cp $B/stir/triton-autoresearch/profiles/1-* $B/prof-ram-k$((1<<k))/
  echo saved k=$((1<<k))
done
echo done3
