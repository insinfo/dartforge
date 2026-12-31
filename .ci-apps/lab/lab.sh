# JS174: the whole corpus/js in production with and without the change; the programs that differ against dart2js; bytes of the apps.
R=$PWD; J=$R/target/release/dartforge-jsprod; L=$R/.ci-apps/lab; mkdir -p /tmp/r /tmp/v; cd /tmp/v; K=DARTFORGE_JSPROD_LIST_TYPE
run() { { echo 'globalThis.self ??= globalThis;'; cat $1.js; } > $1.run.js; timeout 60 node $1.run.js > $1.txt 2>&1; echo "[exit $?]" >> $1.txt; }
one() { local p=$1 l=$2 n=$(basename $1 .dart); mkdir -p $n-$l; cd $n-$l
  for s in 0 1; do env $K=$s timeout 120 $J $p -o s$s.js -O$l > s$s.log 2>&1 || { echo "$n O$l does not compile"; return; }; done
  b="$(stat -c %s s0.js) $(stat -c %s s1.js)"; cmp -s s0.js s1.js && { echo "$n O$l same $b"; return; }
  run s0; run s1; cmp -s s0.txt s1.txt && { echo "$n O$l bytes $b"; return; }
  timeout 180 dart compile js -O$l --no-minify --no-source-maps -o d.js $p > d.log 2>&1 && run d
  echo "$n O$l text $b: with $(diff d.txt s1.txt | grep -c '^>') without $(diff d.txt s0.txt | grep -c '^>') lines not of dart2js"; mkdir -p /tmp/r/$n-$l; cp *.txt /tmp/r/$n-$l/; }
export -f run one; export J K
cp $L/case797.dart .
for l in 1 4; do ls $PWD/case797.dart $R/corpus/js/*.dart | xargs -P 4 -I{} bash -c "one {} $l"; done 2>&1 | tee /tmp/r/corpus.txt
echo SUMMARY; grep " text " /tmp/r/corpus.txt; grep -c " same " /tmp/r/corpus.txt; grep -c " bytes " /tmp/r/corpus.txt; grep "not compile" /tmp/r/corpus.txt | head -40
A=/tmp/apps; mkdir -p $A; X=e5c69396035864576f82d84829f134e2796a9167; (cd $R; git cat-file -e $X || git fetch -q origin $X; git show $X:apps.tar.xz | tar xJ -C $A); mkdir -p $A/web; curl -sSfL https://pub.dev/api/archives/web-1.1.1.tar.gz | tar xz -C $A/web
app() { local a=$1 l=$2 s=$3 o=$A/$1-$2-$3; mkdir -p $o; f=; [ $a = extras ] && f=-Dngx.locale=fr; (cd $A/a/$a; env $K=$s timeout 900 $J -O$l --jobs=2 -Dngx.prod=true $f --packages .dart_tool/package_config.json -o $o/main.js web/main.dart > $o/log 2>&1) || tail -3 $o/log
  echo "$a O$l $s $(cat $o/*.js | wc -c) $(for f in $o/*.js; do gzip -9c $f; done | wc -c)"; }
export -f app; export A
for a in showcase forms router extras synth100 synth1000; do for l in 2 4; do for s in 0 1; do echo $a $l $s; done; done; done | xargs -P 3 -I{} bash -c 'app {}' | sort > /tmp/r/apps.txt; cat /tmp/r/apps.txt; true
