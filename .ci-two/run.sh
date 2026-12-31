#!/usr/bin/env bash
# One file as `package:pk/l.dart` and as `../lib/l.dart`, in build_runner, `dart run`, `dart compile js` and `dart analyze`.
set -uo pipefail
rm -rf /tmp/two; cp -r .ci-two /tmp/two; cd /tmp/two || exit 1; mkdir -p later; mv web/bad.dart lib/s.dart later/
dart --version; timeout 300 dart pub get --enforce-lockfile 2>&1 | tail -2; [ -f .dart_tool/package_config.json ] || exit 2
build() { timeout 900 dart run build_runner build --delete-conflicting-outputs "$@" 2>&1 | grep -v '^\[INFO\]' | cut -c1-400 | head -40; }
# Runs what `build -o web:<dir>` wrote for an entry in node; the development output needs a browser, so its modules are listed.
run() { echo "-- $1"; timeout 60 node -e 'globalThis.self=globalThis;require(process.argv[1])' $PWD/$1 2>&1 | head -12; }
look() { echo "-- the libraries of the modules in $1"; find $1 -name '*.js' ! -name 'dart_sdk*' ! -path '*/build_web_compilers/*' | xargs grep -HnoE '(define(Library)?|trackLibraries)\(.{0,300}|"?(package:pk|org-dartlang-app)[^"]*l\.dart"?' 2>/dev/null | cut -c1-420 | sort -u | head -40; }
echo "== release"; build --release -o web:out-rel; run out-rel/main.dart.js
echo "== development"; build -o web:out-dev; look out-dev
echo "== dart run, dart compile js, dart analyze"; timeout 60 dart run web/main.dart; dart compile js -o /tmp/m.js web/main.dart > /tmp/m.txt 2>&1; tail -3 /tmp/m.txt; node /tmp/m.js; dart analyze 2>&1 | tail -12
mv later/bad.dart web/; echo "== the two classes are one type?"; echo "development:"; build -o web:out-dev; echo "release:"; build --release -o web:out-rel; run out-rel/bad.dart.js; dart analyze web/bad.dart | tail -5; timeout 60 dart run web/bad.dart
rm web/bad.dart; mv later/s.dart lib/; echo "import 'package:pk/s.dart'; void main() { print(s()); }" > web/s1.dart
echo "== a library of the package that writes ../lib/l.dart"; echo "development:"; build -o web:out-dev; echo "release:"; build --release -o web:out-rel; run out-rel/s1.dart.js; timeout 60 dart run web/s1.dart
exit 0
