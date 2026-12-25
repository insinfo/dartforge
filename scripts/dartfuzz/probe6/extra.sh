# The objects of JavaScript that are values: ours against dart2js (JS173, JS174); it only informs.
J=$PWD/target/release/dartforge-jsprod; mkdir -p /tmp/v; cp "$P/values.dart" /tmp/v/; cd /tmp/v
dart compile js -O2 --no-source-maps -o theirs.js values.dart > /dev/null; $J values.dart -o ours.js -O2
for w in theirs ours; do { echo 'globalThis.self ??= globalThis;'; cat $w.js; } > $w.run.js; timeout 60 node $w.run.js > $w.txt 2>&1; done
echo "== values, dart2js < > ours"; diff theirs.txt ours.txt; cp theirs.txt /tmp/r/values-dart2js.txt; cp ours.txt /tmp/r/values-ours.txt; cd - > /dev/null
mkdir -p /tmp/apps/web; X=e5c69396035864576f82d84829f134e2796a9167; git cat-file -e $X || git fetch -q origin $X; git show $X:apps.tar.xz | tar xJ -C /tmp/apps
curl -sSfL https://pub.dev/api/archives/web-1.1.1.tar.gz | tar xz -C /tmp/apps/web; echo "== added to two applications"; python3 $P/extras.py $J /tmp/apps 2>&1 | tee /tmp/r/extras.txt | cut -c1-300 | head -60
