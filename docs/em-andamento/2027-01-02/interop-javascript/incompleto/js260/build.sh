#!/bin/bash
# build.sh (heavy.sh): bench.dart with main and dart2js, minified, both SDKs for dart2js and main's 3.14.5 series for the library
D=target/tmp-macrust; . $D/ms/env.sh; cd $D/h7/as; T=$DISK/tools/dart; S=target/tmp-sdk314/out
K=runtime/ddc/dart_sdk.js
for l in 2 4; do
  DARTFORGE_JSPROD_DUMP=$PWD/main.$l.dump DARTFORGE_SDK_LIB=$T/3.6.2/dart-sdk/lib ../bin-f0/dartforge-jsprod bench.dart -O$l -o main.$l.js --dart-sdk-js $K > main.$l.log 2>&1 || cat main.$l.log
  DARTFORGE_ANY_SDK=1 DARTFORGE_CACHE_DIR=$PWD/cache.314 DARTFORGE_JSPROD_DUMP=$PWD/m314.$l.dump $S/on-3.14/release/dartforge-jsprod bench.dart --sdk $T/3.14.5/dart-sdk/lib -O$l -o m314.$l.js > m314.$l.log 2>&1 || cat m314.$l.log
  $T/3.6.2/dart-sdk/bin/dart compile js -O$l --no-source-maps bench.dart -o d2.$l.js > d2.$l.log 2>&1
  $T/3.14.5/dart-sdk/bin/dart compile js -O$l --no-source-maps bench.dart -o d314.$l.js > d314.$l.log 2>&1
done; ls -l *.js; echo BUILD-DONE
