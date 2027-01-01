#!/usr/bin/env bash
# Each commit of the lot: the packages it touches, with their tests, and the executables.
bad=0
for d in .ci-step/*.diff; do
  n=$(basename $d .diff); git apply --whitespace=nowarn $d || { echo "$n: does not apply"; exit 1; }
  p=$(grep -oE '^diff --git a/crates/[a-z0-9_]+/' $d | cut -d/ -f3 | sort -u | while read -r c; do [ -f crates/$c/Cargo.toml ] && sed -n 's/^name = "\(.*\)"/-p \1/p' crates/$c/Cargo.toml | head -1; done | tr '\n' ' ')
  cargo check --locked $p -p dartforge-cli -p dartforge-emit-js-production -p dartforge-differential --all-targets --features dartforge-cli/native,dartforge-cli/jit > /tmp/c.txt 2>&1 && echo "$n compiles ($(grep -c '^warning' /tmp/c.txt) warnings): $p" || { bad=1; echo "$n FAILED"; }
  grep -E '^(error|warning)' -A9 /tmp/c.txt | head -60
done
exit $bad
