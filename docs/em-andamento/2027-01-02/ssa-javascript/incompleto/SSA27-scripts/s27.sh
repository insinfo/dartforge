#!/bin/bash
# s27.sh: the SSA pipeline of main, as it is compiled today, on and off. Correctness (corpus -O1 to -O4 and random programs, with the
# verifier of the graph), sizes, instructions and memory of the applications, and why each function is refused.
cd @ROOT@/target/tmp-js-ssa; . ./env.sh; O=$W/out/s27; B=$R/target/tmp-native/b33m; export DARTFORGE_CACHE_DIR=$O/cache DARTFORGE_WARNINGS=0
cd $R
for l in 1 2 3 4; do for s in 0 1; do DARTFORGE_BIN=$B/dartforge DARTFORGE_JSPROD_SSA=$s DARTFORGE_JSPROD_SSA_VERIFY=1 $B/dartforge-differential --production --level $l --jobs 4 --quiet > $O/corpus$l.$s.log 2>&1
  grep -a 'PROD!\|DEV!\|DARTFORGE!\|^FAIL' $O/corpus$l.$s.log | sort > $O/corpus$l.$s.txt; done
  grep -a 'DartForge production' $O/corpus$l.1.log | cut -c1-70; cmp $O/corpus$l.0.txt $O/corpus$l.1.txt && echo "corpus -O$l: same"; done
python3 scripts/fuzz-js-ssa.py --bin $B --out $O/programs --jobs 4 --seed 270000 --count 300 2>&1 | tail -4
for a in showcase forms router extras synth100 synth1000; do case $a in synth*) cd $PROOF/apps/$a;; *) cd $PROOF/ngx/e2e/apps/$a;; esac
  for l in 1 2 4; do for s in 0 1; do F=$O/$a.$l.$s; rm -f $F.report; DARTFORGE_JSPROD_SSA=$s DARTFORGE_JSPROD_SSA_REPORT=$F.report /usr/bin/time -l $B/dartforge-jsprod -O$l -Dngx.prod=true --packages .dart_tool/package_config.json -o $F.js web/main.dart > $O/log 2> $F.time || { echo "$a $l $s FAILED"; tail -3 $F.time; continue; }
    echo "$a -O$l ssa$s $(wc -c < $F.js) $(gzip -9c $F.js | wc -c) $(awk '/instructions retired/{printf "%.2fG ",$1/1e9} /peak memory/{printf "%.0fMB",$1/1048576}' $F.time)"; done; done; done
cd $R
for p in bench/performance/*.dart bench/comparison/{async_await,bench,collection_operations,color_numeric,json_encode,nullable_equality,string_buffer,utf8_convert}.dart; do n=$(basename $p .dart); for s in 0 1; do F=$O/b-$n.4.$s; rm -f $F.report; DARTFORGE_JSPROD_SSA=$s DARTFORGE_JSPROD_SSA_REPORT=$F.report $B/dartforge-jsprod -O4 $p -o $F.js > $O/log 2>&1 || { echo "$n $s FAILED $(head -1 $O/log | cut -c1-150)"; continue; }; done
  echo "$n $(wc -c < $O/b-$n.4.0.js) $(wc -c < $O/b-$n.4.1.js)"; done
echo S27-DONE
