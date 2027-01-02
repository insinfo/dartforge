#!/bin/bash
. target/tmp-macrust/ms/env.sh; cd $DISK/MyRustProjects/dartforge
T=${1:-$(cat target/tmp-tools/land/TIP)}; D=$PWD/target/tmp-macrust/h7/j234
for p in lazy choice; do python3 $D/mk.py $T $p || exit 1; done; python3 target/tmp-tools/names.py $T $D/js400.diff $D/js234.diff
for f in js400 js234; do GIT_INDEX_FILE=$D/idx2 git read-tree $T && GIT_INDEX_FILE=$D/idx2 git apply --cached --check $D/$f.diff && echo "$f applies"; done
GIT_INDEX_FILE=$D/idx2 git apply --cached $D/js400.diff && GIT_INDEX_FILE=$D/idx2 git apply --cached --check $D/js234.diff && echo "both apply"
