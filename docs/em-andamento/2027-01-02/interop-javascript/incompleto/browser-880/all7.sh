#!/bin/bash
# all7.sh: every run of the lazy installation on the published $B7 (it has JS158)
cd target/tmp-macrust/h7/adv; T=target; H=$T/tmp-tools/heavy.sh; J=$T/tmp-macrust/h7/j234
while :; do for d in $(ls -t $T/tmp-main/bin); do [ -x $T/tmp-main/bin/$d/dartforge-jsprod ] && git -C $T/.. merge-base --is-ancestor 5129f03b3 $d 2> /dev/null && break 2; done; sleep 30; done; sleep 20; export B7=$d; echo "compiler $B7"
echo "== node"; $H bash $J/simrun7.sh > $J/simrun7.out 2>&1; grep -c 'diff 0 ' $J/simrun7.out; grep -v 'diff 0 ' $J/simrun7.out | head
$H bash $J/foreign7.sh > $J/foreign7.out 2>&1; grep -c 'diff 0 ' $J/foreign7.out; grep -v 'diff 0 ' $J/foreign7.out | head -20
echo "== programs"; $H bash $PWD/wf7.sh > wf7.out 2>&1; $H bash $PWD/wg7.sh > wg7.out 2>&1
for d in fw-d fw-m1 fw-n1 fw-m4 fw-n4 rv-d rv-m; do bash push.sh $d; done
for l in 1 4; do python3 cmp.py fw-m$l.txt fw-n$l.txt fw-d.txt | cut -c1-400; done
echo "== 880"; S=$DISK/tools/dart/3.6.2/dart-sdk/lib
$H bash $PWD/c7.sh m7-1 1 $S; $H bash $PWD/c7.sh n7-1 1 $J/sim7/lib; $H bash $PWD/c7.sh n7-4 4 $J/sim7/lib
for d in m7-1 n7-1 n7-4; do bash push.sh $d; done
for n in n7-1 n7-4; do python3 cmp.py m7-1.txt $n.txt ref.txt > c-$n.txt; tail -2 c-$n.txt | cut -c1-300; done
python3 cmp.py mn-1.txt m7-1.txt ref.txt > c-m7.txt; tail -2 c-m7.txt | cut -c1-300
echo "== the tests of the SDK"; mkdir -p off7-m off7-n; $H bash $PWD/off7.sh > off7.out 2>&1; tail -3 off7.out
for d in off7-m off7-n; do sed -i '' 's/: 8000/: 20000/' $d/index.html; done
bash push.sh off7-m; cp off7-m.txt off7-m.1.txt; bash push.sh off7-n; bash push.sh off7-m
python3 cmp.py off7-m.1.txt off7-m.txt | tail -1 | cut -c1-200; python3 cmp.py off7-m.1.txt off7-n.txt > c-off7.txt; tail -1 c-off7.txt | cut -c1-300
