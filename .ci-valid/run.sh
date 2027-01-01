#!/usr/bin/env bash
# The programs of the public packages whose dependencies are not all in the package list.
set -uo pipefail
export CARGO_TERM_COLOR=never; V=/tmp/valid; mkdir -p $V/dist/fe $V/t /tmp/dart/3.6.2 /tmp/pub $V/logs
ln -s /opt/dart-sdk /tmp/dart/3.6.2/dart-sdk
cargo build --locked --release -p dartforge-cli 2>&1 | grep -E '^(error|warning)|Finished' -A12 | head -40; cp target/release/dartforge $V/dist/fe/lot || exit 1
python3 - <<'P'
import json,os
s='/opt/dart-sdk/lib/'; o='/tmp/valid/t/sdk-all/'; os.makedirs(o)
for n in os.listdir(s):
    if n!='libraries.json': os.symlink(s+n,o+n)
t=json.load(open(s+'libraries.json')); t['dartdevc']['libraries'].update(ffi={'uri':'ffi/ffi.dart'},mirrors={'uri':'mirrors/mirrors.dart'},nativewrappers={'uri':'html/dartium/nativewrappers.dart'}); json.dump(t,open(o+'libraries.json','w'))
P
cp .ci-valid/pubspec.* /tmp/pub/ && ( cd /tmp/pub && dart pub get --enforce-lockfile 2>&1 | tail -3 ) || exit 1
LIMIT=2400 python3 .ci-valid/check.py
