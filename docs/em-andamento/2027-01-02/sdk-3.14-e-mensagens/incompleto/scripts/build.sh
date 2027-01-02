#!/bin/bash
# build.sh NAME BASETREE : edit script out/msgfam/NAME.py on BASETREE -> out/msgfam/NAME.diff, NAME.tree, NAME.log
W=/Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-sdk314; cd $W; export GIT_DIR=$W/../../.git; M=$W/out/msgfam
BT=$(git rev-parse "$2^{tree}")
{ T=$(bash out/mkdiff.sh $BT $M/$1.py $M/$1.diff | tail -1); N=$(bash out/port/fmtree.sh $BT $T $M/$1.diff | tail -1); bash out/port/fmt.sh $BT $N; echo $N > $M/$1.tree; echo $BT > $M/$1.base
/usr/bin/python3 -I ../tmp-tools/names.py $BT $M/$1.diff | tail; git diff --stat $BT $N; shasum -a 256 $M/$1.diff; } > $M/$1.log 2>&1; cat $M/$1.log
