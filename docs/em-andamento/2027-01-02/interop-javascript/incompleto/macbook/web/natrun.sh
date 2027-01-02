#!/bin/bash
# natrun.sh DIR: runs every executable of DIR/bin, output and exit code into DIR/got.
export DARTFORGE_HEAP_MAX_MB=${DARTFORGE_HEAP_MAX_MB:-256}
cd "$1" || exit 1; rm -rf got; mkdir got; n=0
for f in bin/*; do k=$(basename $f); case $k in *.dylib) continue;; esac; ./watch.sh 300 ./$f > got/$k 2> err < /dev/null; r=$?; [ $r -gt 128 ] && head -3 err >> got/$k; echo "exit $r" >> got/$k; n=$((n + 1)); done
rm -f err; echo "$n executables ran"
