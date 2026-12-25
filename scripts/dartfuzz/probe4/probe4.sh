#!/usr/bin/env bash
# probe4.sh: the test of the rejections, and who refuses a constant number in a constant collection.
set -uo pipefail
cd "$(dirname "$0")"; P=$PWD; cd ../../..; O=$PWD/short-reports; rm -rf "$O"; mkdir -p "$O"
curl -sSfL -o /tmp/d14.zip https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.5/sdk/dartsdk-linux-x64-release.zip && unzip -q /tmp/d14.zip -d /tmp/d14
export D14=/tmp/d14/dart-sdk FORGE=$PWD/target/release/dartforge JSPROD=$PWD/target/release/dartforge-jsprod
python3 -I "$P/verdicts.py" 2>&1 | tee "$O/verdicts.txt"
cargo test --release -p dartforge-emit-js --test rejection 2>&1 | tail -150 | tee "$O/rejection.txt" | cut -c1-300
echo PROBE-DONE
