#!/usr/bin/env bash
# nul.sh: the texts with a NUL in the VM 3.6.2 and 3.14.5, `dart run` and an executable.
cd "$(dirname "$0")"; mkdir -p /tmp/s314
curl -sSfL -o /tmp/d314.zip https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.5/sdk/dartsdk-linux-x64-release.zip && unzip -q /tmp/d314.zip -d /tmp/s314
for d in /opt/dart-sdk/bin/dart /tmp/s314/dart-sdk/bin/dart; do echo "NUL $($d --version 2>&1)"; for p in nul1 nul2; do echo "NUL run $p"; timeout 60 $d $p.dart 2>&1 | cat -v | sed 's/^/NUL   /'; timeout 120 $d compile exe $p.dart -o /tmp/$p >/dev/null 2>&1; echo "NUL exe $p"; timeout 60 /tmp/$p 2>&1 | cat -v | sed 's/^/NUL   /'; done; done; true
