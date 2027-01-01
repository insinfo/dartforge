# Sizes at -O4 of the programs with interop or the DOM: main (HEAD^), the change, dart2js 3.6.2 and 3.14.5; plain and gzip. Then the other programs, byte by byte.
R=$PWD; L=$R/.ci-apps/lab; mkdir -p /tmp/r /tmp/v/{main,new,d36,d314} /tmp/bin
cp $R/target/release/dartforge-jsprod /tmp/bin/new
(cd $R && git checkout -q HEAD^ -- crates && cargo build --locked --release -p dartforge-emit-js-production 2>&1 | tail -3 && cp target/release/dartforge-jsprod /tmp/bin/main && git checkout -q HEAD -- crates)
curl -sSfL -o /tmp/d14.zip https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.5/sdk/dartsdk-linux-x64-release.zip && unzip -q /tmp/d14.zip -d /tmp/d14
both() { [ -f $1 ] && echo "$(stat -c %s $1) $(gzip -9nc $1 | wc -c)" || echo "- -"; }
row() { rm -f /tmp/v/*/a.js*; for w in main new; do /tmp/bin/$w $2 -o /tmp/v/$w/a.js -O4 > /tmp/v/$w.log 2>&1; done
  dart compile js -O4 --no-source-maps -o /tmp/v/d36/a.js $2 > /tmp/v/d36.log 2>&1; /tmp/d14/dart-sdk/bin/dart compile js -O4 --no-source-maps -o /tmp/v/d314/a.js $2 > /tmp/v/d314.log 2>&1 || { echo "## $1 3.14.5: $(grep -m1 Error /tmp/v/d314.log | cut -c1-160)"; }
  echo "$1 $(both /tmp/v/main/a.js) $(both /tmp/v/new/a.js) $(both /tmp/v/d36/a.js) $(both /tmp/v/d314/a.js)"; }
{ for f in $L/*.dart; do row $(basename $f) $f; done; for f in corpus/js/*; do m=$f; [ -d $f ] && m=$f/main.dart; [ -f $m ] || continue
  grep -rqE "^(import|export) .(dart:(html|svg|indexed_db|web_|js)|package:js/)" $f && row $(basename $f) $m; done; } > /tmp/r/sizes.txt; grep -E "^dom_|^966" /tmp/r/sizes.txt
mkdir -p /tmp/e
{ for p in dynamic_event other_window; do for l in 1 4; do for w in main new; do /tmp/bin/$w $L/$p.dart -o /tmp/e/$w.js -O$l > /dev/null 2>&1; echo "$p $w -O$l: $(timeout 30 node -r $L/pre.cjs /tmp/e/$w.js 2>&1 | grep -E 'Error|^true|^false' | cut -c1-150 | tr '\n' '|')"; done; done
dart compile js -O1 -o /tmp/e/d36.js $L/$p.dart > /dev/null; echo "$p dart2js: $(timeout 30 node -r $L/pre.cjs /tmp/e/d36.js 2>&1 | grep -E 'Error|^true|^false' | cut -c1-150 | tr '\n' '|')"; done
same=0; for f in corpus/js/*; do m=$f; [ -d $f ] && m=$f/main.dart; [ -f $m ] || continue
  grep -rqE "^(import|export) .(dart:(html|svg|indexed_db|web_|js)|package:js/)" $f && continue
  rm -f /tmp/v/*/a.js*; for w in main new; do /tmp/bin/$w $m -o /tmp/v/$w/a.js -O4 > /dev/null 2>&1; done
  [ -f /tmp/v/main/a.js ] || { echo "NC $(basename $f)"; continue; }; rm -f /tmp/v/*/*.deps
  if diff -r /tmp/v/main /tmp/v/new > /dev/null; then same=$((same+1)); else echo "DIFFERENT $(basename $f)"; fi; done
echo "the same files: $same"; } > /tmp/r/out.txt 2>&1; grep -vc "^NC" /tmp/r/out.txt; tail -30 /tmp/r/out.txt | cut -c1-200; echo LAB-DONE
