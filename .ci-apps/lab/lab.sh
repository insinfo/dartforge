# The JavaScript values of each program: dart2js of two SDKs at -O1 and -O4 against ours; it only informs.
J=$PWD/target/release/dartforge-jsprod; L=$PWD/.ci-apps/lab; mkdir -p /tmp/r /tmp/v; cd /tmp/v
curl -sSfL -o sdk.zip https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.5/sdk/dartsdk-linux-x64-release.zip && unzip -q sdk.zip; node --version
run() { { echo 'globalThis.self ??= globalThis;'; cat $1.js; } > $1.run.js; timeout 120 node $1.run.js > /tmp/r/$1.txt 2>&1; echo "$1: exit $? $(wc -l < /tmp/r/$1.txt) lines, $(stat -c %s $1.js) bytes"; }
for f in $L/*.dart; do p=$(basename $f .dart); cp $f .
  for l in 1 4; do
    dart compile js -O$l --no-minify --no-source-maps -o $p-d36-$l.js $p.dart > $p.log 2>&1 || tail -5 $p.log; run $p-d36-$l
    ./dart-sdk/bin/dart compile js -O$l --no-minify --no-source-maps -o $p-d314-$l.js $p.dart > $p.log 2>&1 || tail -5 $p.log; run $p-d314-$l
    $J $p.dart -o $p-ours-$l.js -O$l > $p.log 2>&1 || tail -5 $p.log; run $p-ours-$l
    echo "== $p -O$l, dart2js 3.6.2 < > ours"; diff /tmp/r/$p-d36-$l.txt /tmp/r/$p-ours-$l.txt | cut -c1-240 | head -400
  done
  echo "== $p, dart2js 3.6.2 -O1 < > -O4"; diff /tmp/r/$p-d36-1.txt /tmp/r/$p-d36-4.txt | cut -c1-240 | head -60
  echo "== $p, dart2js 3.6.2 < > 3.14.5"; diff /tmp/r/$p-d36-1.txt /tmp/r/$p-d314-1.txt | cut -c1-240 | head -100; done; cp *-ours-*.js /tmp/r/; true
