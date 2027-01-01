# runtimeType and `==`: main (HEAD^), the change, and the change without the identity `==`; only the JavaScript, the times are taken elsewhere.
R=$PWD; mkdir -p /tmp/r /tmp/v /tmp/bin; L=$R/.ci-apps/lab; cd /tmp/v; cp $L/*.dart $L/*.cjs .
cp $R/target/release/dartforge-jsprod /tmp/bin/new
(cd $R && git checkout -q HEAD^ -- crates && cargo build --locked --release -p dartforge-emit-js-production 2>&1 | tail -3 && cp target/release/dartforge-jsprod /tmp/bin/main && git checkout -q HEAD -- crates)
one() { out=$1; shift; "$@" > c.log 2>&1 || { echo "COMPILE $out"; tail -5 c.log; }; }
for p in maps bench; do for l in 2 4; do
  dart compile js -O$l --no-source-maps -o /tmp/r/$p-dart2js-$l.js $p.dart > c.log 2>&1
  for w in main new; do one $p-$w-$l /tmp/bin/$w $p.dart -o /tmp/r/$p-$w-$l.js -O$l; done
  DARTFORGE_JSPROD_IDENTITY_EQUALS=0 one $p-types-$l /tmp/bin/new $p.dart -o /tmp/r/$p-types-$l.js -O$l
  for w in main new types dart2js; do { echo 'globalThis.self ??= globalThis;'; cat /tmp/r/$p-$w-$l.js; } > x.js; timeout 120 node -r ./setup.cjs x.js > /tmp/r/$p-$w-$l.txt 2>&1; echo "$p-$w-$l $(stat -c %s /tmp/r/$p-$w-$l.js) bytes $(tail -1 /tmp/r/$p-$w-$l.txt)"; done; done; done
cd $R; for f in corpus/js/*; do m=$f; [ -d $f ] && m=$f/main.dart; [ -f $m ] || continue
  /tmp/bin/main $m -o /tmp/v/a.js -O4 > /dev/null 2>&1 && /tmp/bin/new $m -o /tmp/v/b.js -O4 > /dev/null 2>&1 || { echo "NC $(basename $f)"; continue; }
  # JS190 and JS191 alone: the rest off.
  DARTFORGE_JSPROD_RUNTIME_TYPE=0 DARTFORGE_JSPROD_IDENTITY_EQUALS=0 /tmp/bin/new $m -o /tmp/v/c.js -O4 > /dev/null 2>&1; same=diff; cmp -s /tmp/v/a.js /tmp/v/c.js && same=same
  i=-; grep -rqE "js_interop|dart:js|dart:html" $f && i=interop; echo "$(basename $f) $(stat -c %s /tmp/v/a.js) $(stat -c %s /tmp/v/b.js) $i $(stat -c %s /tmp/v/c.js) $same"; done > /tmp/r/sizes.txt
grep -c ^NC /tmp/r/sizes.txt; grep -v ^NC /tmp/r/sizes.txt | awk '{n++; a+=$2; b+=$3; if($3>$2){g++; r=$3-$2; if(r>x){x=r; w=$0}} if($3<$2)d++} $4=="-"{p++; if($6=="same")q++; else if(z++<8) print "JS190 changes", $0} $4!="-"{ia+=$2; ic+=$5} END{print n" programs, "a" -> "b"; "g+0" grew, "d+0" shrank, worst +"x" ("w")"; print "JS190 alone, programs, without interop: "q" of "p" are the same file; with interop "ia" -> "ic}'; rm -f /tmp/r/*.deps
./target/release/dartforge-jsprod --version >/dev/null 2>&1; echo LAB-DONE
