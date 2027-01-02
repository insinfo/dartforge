#!/bin/bash
# go.sh SHA9 "CASE..." "MODE...": corpus cases with our binary in each mode, against the expected text or the VM 3.6.2
cd /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-sdk314; . ./env.sh; H=$1; S=$R/target/tmp-main/src-$H; B=$R/target/tmp-main/bin/$H/dartforge
export DARTFORGE_NATIVE_SDK=$S/native_sdk DARTFORGE_NATIVE_CACHE=$W/out/msg/cache; unset DARTFORGE_LIB
O=$W/out/c272; cd $S/corpus/native
for c in $2; do f=$(ls ${c}_*.dart); e=${f%.dart}.expected.txt
[ -f $O/$c.exp ] || { if [ -f $e ]; then cp $e $O/$c.exp; else perl -e 'alarm 60; exec @ARGV' $D36/bin/dart $f > $O/$c.exp 2>/dev/null; fi; }
for m in $3; do case $m in
exe) a="";; opt) a=--optimize;; arc|gc|hybrid) a="--memory $m";; jit) a=;; esac
if [ $m = jit ]; then perl -e 'alarm 100; exec @ARGV' $B run $f --sdk $D36/lib > $O/$c.$m 2> $O/$c.$m.err; x=$?
else $B compile-native $f -o $O/$c.$m.exe --sdk $D36/lib $a > $O/$c.$m.log 2>&1 || { echo "$c $m NOT COMPILED"; tail -3 $O/$c.$m.log; continue; }
perl -e 'alarm 60; exec @ARGV' $O/$c.$m.exe > $O/$c.$m 2> $O/$c.$m.err; x=$?; rm -f $O/$c.$m.exe; fi
cmp -s $O/$c.exp $O/$c.$m && echo "$c $m equal (exit $x)" || echo "$c $m DIFF (exit $x) $(diff $O/$c.exp $O/$c.$m | grep -c '^[<>]')"; done; done
