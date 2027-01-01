#!/bin/bash
# Only for a proof: the analyzer and production JavaScript before (HEAD~1) and after (HEAD), and the official tools.
O=/tmp/pair; mkdir -p $O; R=$PWD; P=$R/scripts/pair
for t in old new; do
  [ $t = old ] && git checkout -q HEAD~1 || git checkout -q "$CIRCLE_SHA1"
  cargo build --locked --release -p dartforge-cli -p dartforge-emit-js-production -p dartforge-parity || exit 1
  for b in dartforge dartforge-jsprod dartforge-parity; do cp target/release/$b $O/$b-$t || exit 1; done
done
for t in old new; do $O/dartforge-parity-$t scoreboard --workers 2 --details > $O/score-$t.txt 2> $O/score-$t.err; echo "scoreboard $t: exit $?, $(wc -l < $O/score-$t.txt) lines"; done
diff $O/score-old.txt $O/score-new.txt > $O/score.diff && echo "scoreboards identical" || { echo "scoreboards differ"; head -60 $O/score.diff; }
for g in diagnostics inference js native modern; do
  for t in old new; do $O/dartforge-$t analyze --format=json --all corpus/$g > $O/json-$t-$g.txt 2>&1; echo "analyze $t $g: exit $?, $(wc -c < $O/json-$t-$g.txt) bytes"; done
  cmp -s $O/json-old-$g.txt $O/json-new-$g.txt && echo "$g: same output" || { echo "$g: DIFFERENT"; python3 $P/json-pair.py $O/json-old-$g.txt $O/json-new-$g.txt; }
done
cd $P
for v in 3.6.2:t36:/opt/dart-sdk 3.14.5:t36:/tmp/dart314/dart-sdk 3.14.5:tnew:/tmp/dart314/dart-sdk; do IFS=: read n d s <<< "$v"; o=$O/off-$n-$d; mkdir -p $o
  $s/bin/dart analyze --format=machine $d > $o/analyze.txt 2> /dev/null
  for f in $d/[cds]*.dart; do b=$(basename $f .dart); timeout 60 $s/bin/dart run $f > $o/$b.out 2> $o/$b.err; echo "exit $?" >> $o/$b.out; done; done
for t in old new; do for d in t36 tnew; do o=$O/our-$t-$d; mkdir -p $o; for f in $d/[cds]*.dart; do b=$(basename $f .dart)
  $O/dartforge-$t analyze --format=json --all $f > $o/$b.json 2>&1
  DARTFORGE_JSPROD_STRICT=1 $O/dartforge-jsprod-$t $f --enable-asserts -O1 -o $o/$b.js > $o/$b.log 2>&1 && timeout 30 node -e 'globalThis.self=globalThis;require(process.argv[1])' $o/$b.js > $o/$b.out 2>&1; rm -f $o/$b.js; done; done; done
rm -f $O/dartforge*; echo PAIR-DONE
