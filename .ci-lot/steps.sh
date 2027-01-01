#!/usr/bin/env bash
# Each commit of the lot by itself, over the ones before it: its packages with their tests, and the executables. Then what clippy says now and did not say before.
set -u; bad=0; F="--features dartforge-cli/native,dartforge-cli/jit"; L=$PWD/.ci-lot
git worktree add -q /tmp/w HEAD^; cd /tmp/w; export CARGO_TARGET_DIR=/tmp/wt
P=$(cat $L/steps/*.diff | grep -oE '^diff --git a/crates/[a-z0-9_]+/' | cut -d/ -f3 | sort -u | while read -r c; do sed -n 's/^name = "\(.*\)"/-p \1/p' crates/$c/Cargo.toml | head -1; done | tr '\n' ' ')
lint() { cargo clippy --locked $P -p dartforge-cli --all-targets $F --message-format short > /tmp/lc 2>&1 || { bad=1; echo "clippy did not run"; tail -5 /tmp/lc | cut -c1-300; }; grep -E '^crates.*(warning|error)' /tmp/lc | sed -E 's/:[0-9]+:[0-9]+:/:/' | sort > $1; echo "clippy: $(wc -l < $1) messages"; }
lint /tmp/l0
for d in $L/steps/*.diff; do n=$(basename $d .diff); git apply --whitespace=nowarn $d || { echo "$n: does not apply"; exit 1; }
  p=$(grep -oE '^diff --git a/crates/[a-z0-9_]+/' $d | cut -d/ -f3 | sort -u | while read -r c; do sed -n 's/^name = "\(.*\)"/-p \1/p' crates/$c/Cargo.toml | head -1; done | tr '\n' ' ')
  cargo check --locked $p -p dartforge-cli -p dartforge-emit-js-production -p dartforge-differential --all-targets --keep-going $F > /tmp/c 2>&1 && echo "$n compiles ($(grep -c '^warning' /tmp/c) warnings): $p" || { bad=1; echo "$n FAILED"; }
  grep -E '^(error|warning)' -A14 /tmp/c | head -90
  git diff --name-only | grep '\.rs$' | xargs rustfmt --edition 2024 --check 2>&1 | grep '^Diff' | head -5
done
lint /tmp/l1; echo "clippy, new:"; comm -13 /tmp/l0 /tmp/l1; exit $bad
