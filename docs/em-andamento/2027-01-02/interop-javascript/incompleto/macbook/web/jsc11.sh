#!/bin/bash
# jsc11.sh FILE...: (caffeinate apart: a protected binary drops the DYLD_ variables)
# runs the files in the JavaScript engine of Safari 11.1.2 on the MacBook.
W=$(cd "$(dirname "$0")/.." && pwd); D=dfwork/web/jsc11
ssh $MACBOOK "mkdir -p ~/$D"; scp -q "$W/web/jsch.m" "$@" $MACBOOK:$D/
N=(); for f in "$@"; do N+=("$(basename "$f")"); done
ssh $MACBOOK "cd ~/$D && { [ jsch -nt jsch.m ] || clang -O1 -fobjc-arc -framework Foundation -framework JavaScriptCore jsch.m -o jsch 2>&1 | grep -v warning | head; } ; caffeinate -i -t 3600 & c=\$!; DYLD_VERSIONED_FRAMEWORK_PATH=/System/Library/StagedFrameworks/Safari ./jsch ${N[*]}; r=\$?; kill \$c; exit \$r"
