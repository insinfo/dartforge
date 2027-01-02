#!/bin/bash
W=/Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-sdk314; cd $W; export GIT_DIR=$W/../../.git
B=$(git rev-parse ${1:-main}); BT=$(git rev-parse "${B}^{tree}"); echo $B > out/fin/n147.base
T=$(bash out/mkdiff.sh $B $W/out/n147.py $W/out/fin/n147.diff | tail -1); T=$(bash out/port/fmtree.sh $BT $T $W/out/fin/n147.diff | tail -1); bash out/port/fmt.sh $BT $T; echo $T | tee out/fin/n147.tree
/usr/bin/python3 -I ../tmp-tools/names.py $B out/fin/n147.diff | tail
shasum -a 256 out/fin/n147.diff
