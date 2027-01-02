#!/bin/bash
# run.sh FILE...: the errors of the official front ends, per target and version.
B=/path/to/tools/dart; O=/tmp/work/v314; mkdir -p $O
for f in "$@"; do b=$(basename $f .dart)
 for v in 3.6.2 3.14.5; do K=$B/$v/dart-sdk; s=$K/bin/snapshots
  if [ -f $s/dartdevc.dart.snapshot ]; then ddc="$K/bin/dart $s/dartdevc.dart.snapshot"; else ddc="$K/bin/dartaotruntime $s/dartdevc_aot.dart.snapshot"; fi
  echo "== $b ddc $v"; $ddc --modules=es6 -o $O/$b.js $b.dart 2>&1 | grep -v '^Unhandled\|^#' | cut -c1-200 | head -${H:-40}
  echo "== $b dart2js $v"; $K/bin/dart compile js -O1 -o $O/$b.d.js $b.dart 2>&1 | cut -c1-200 | grep -v "^Compiled\|^$" | head -${H:-40}
  echo "== $b vm $v"; $K/bin/dart compile kernel -o $O/$b.dill $b.dart 2>&1 | cut -c1-200 | grep -v "^Compiled\|^$" | head -${H:-40}
 done; done
