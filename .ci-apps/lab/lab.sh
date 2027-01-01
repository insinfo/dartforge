# JS173: catch.dart with and without it from one compiler, and its bytes.
R=$PWD; J=$R/target/release/dartforge-jsprod; mkdir -p /tmp/r /tmp/v; cd /tmp/v; cp $R/.ci-apps/lab/*.dart .; echo 'void main() { print("hello"); }' > hello.dart
echo 'void main() { try { print(int.parse("x")); } catch (e) { print(e); } }' > small.dart
for l in 2 4; do
  dart compile js -O$l --no-source-maps -o /tmp/r/catch-dart2js-$l.js catch.dart > c.log 2>&1 || tail -5 c.log
  $J catch.dart -o /tmp/r/catch-with-$l.js -O$l > c.log 2>&1 || tail -5 c.log; DARTFORGE_JSPROD_JS_VALUES=0 $J catch.dart -o /tmp/r/catch-without-$l.js -O$l > c.log 2>&1 || tail -5 c.log
done
for p in catch hello small; do for l in 1 2 3 4; do for s in 1 0; do DARTFORGE_JSPROD_JS_VALUES=$s $J $p.dart -o s.js -O$l > c.log 2>&1 || tail -3 c.log; echo "$p O$l values=$s $(stat -c %s s.js) gzip $(gzip -9c s.js | wc -c)"; [ $l = 2 ] && cp s.js /tmp/r/size-$p-$s.js; done; done; done
A=/tmp/apps; mkdir -p $A; X=e5c69396035864576f82d84829f134e2796a9167; (cd $R; git cat-file -e $X || git fetch -q origin $X; git show $X:apps.tar.xz | tar xJ -C $A); mkdir -p $A/web; curl -sSfL https://pub.dev/api/archives/web-1.1.1.tar.gz | tar xz -C $A/web
app() { local a=$1 l=$2 s=$3 o=$A/$1-$2-$3; mkdir -p $o; f=; [ $a = extras ] && f=-Dngx.locale=fr; (cd $A/a/$a; DARTFORGE_JSPROD_JS_VALUES=$s timeout 900 $J -O$l --jobs=2 -Dngx.prod=true $f --packages .dart_tool/package_config.json -o $o/main.js web/main.dart > $o/log 2>&1) || tail -3 $o/log
  echo "$a O$l $s $(cat $o/*.js | wc -c) $(for f in $o/*.js; do gzip -9c $f; done | wc -c)"; }
export -f app; export A J
for a in showcase forms router extras synth100 synth1000; do for l in 2 4; do for s in 0 1; do echo $a $l $s; done; done; done | xargs -P 3 -I{} bash -c 'app {}' | sort | tee /tmp/r/apps.txt
true
