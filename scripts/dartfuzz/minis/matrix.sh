#!/usr/bin/env bash
# matrix.sh: matrix.py on CircleCI.
set -uo pipefail
cd "$(dirname "$0")"; R=$PWD/../../..; O=$R/short-reports; rm -rf "$O"; mkdir -p "$O"
curl -sSfL -o /tmp/d14.zip https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.5/sdk/dartsdk-linux-x64-release.zip && unzip -q /tmp/d14.zip -d /tmp/d14
export D36=$DART_SDK D14=/tmp/d14/dart-sdk F=$R/target/release/dartforge J=$R/target/release/dartforge-jsprod NODE=node
echo 'void main() { print("ready"); }' > /tmp/hello.dart; $F aot /tmp/hello.dart /tmp/hello --optimize > /dev/null 2>&1
python3 -I matrix.py /tmp/matrix > "$O/matrix.txt" 2>&1; cat "$O/matrix.txt" | cut -c1-400
cd /tmp; cp "$R/scripts/dartfuzz/minis/probe_expando.dart" p.dart; { for d in $D36 $D14; do echo "== $d"; $d/bin/dart p.dart; $d/bin/dart compile js -O1 -o pj.js p.dart > /dev/null; node pj.js; done; echo "== ours"; $F aot p.dart pe && ./pe; $J p.dart -o po.js -O2 && node po.js; } > "$O/probe.txt" 2>&1; cat "$O/probe.txt"
cd /tmp/matrix && tar -czf "$O/matrix.tgz" $(find . -name '*.txt' -o -name 'all.dart'); echo MINI-DONE
