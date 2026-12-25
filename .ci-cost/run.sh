#!/usr/bin/env bash
# base: the parent commit; mid: this one without .ci-cost/after.diff; new: this one.
set -euo pipefail
mkdir -p /tmp/cost
build() { # name, tree
  (cd "$2" && CARGO_TARGET_DIR=/tmp/target-$1 cargo build --locked --release -p dartforge-cli --features dartforge-cli/native)
  sha256sum "/tmp/target-$1/release/dartforge"; }
here=$PWD
git worktree add /tmp/base HEAD^; git worktree add /tmp/mid HEAD
(cd /tmp/mid && git apply -R .ci-cost/after.diff)
for t in base mid; do build $t /tmp/$t; done; build new "$here"
for t in base mid new; do
  mkdir -p /tmp/cost/$t; f=/tmp/target-$t/release/dartforge
  for p in hello finally events; do for o in "" --optimize; do $f aot .ci-cost/$p.dart /tmp/cost/$t/$p$o $o > /tmp/cost/log 2>&1 || { tail -5 /tmp/cost/log; exit 1; }; done; done
  $f aot bench/http/server.dart /tmp/cost/$t/server --optimize > /tmp/cost/log 2>&1 || { tail -5 /tmp/cost/log; exit 1; }
done
