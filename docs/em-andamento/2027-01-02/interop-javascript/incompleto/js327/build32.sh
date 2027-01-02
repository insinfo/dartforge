#!/bin/bash
# build32.sh WHAT LEVEL: the pages of c32.dart (WHAT: m, 3.6.2 or 3.14.5)
K=target/tmp-macrust; . $K/ms/env.sh; cd $K/h7/calls; export DARTFORGE_CACHE_DIR=$PWD/cache
for t in 0 1 2 3 4 8 32; do
 if [ $1 = m ]; then ../bin-f0/dartforge-jsprod c32.dart -Dtexts=$t -O$2 -o pages/m.$2.$t.js 2>log || { cat log; exit 1; }
 else o=tmp.$1.$2.$t.js; $DISK/tools/dart/$1/dart-sdk/bin/dart compile js -Dtexts=$t -O$2 -o $o c32.dart >log.d 2>&1 || { cat log.d; exit 1; }; mv $o pages/d$1.$2.$t.js; rm -f $o.map $o.deps; fi
done
