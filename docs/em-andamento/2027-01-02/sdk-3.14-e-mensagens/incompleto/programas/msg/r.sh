#!/bin/bash
# r.sh NAME...: both VMs and our executable (f50d5d421)
cd /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-sdk314; . ./env.sh; H=${H:-f50d5d421}
export DARTFORGE_NATIVE_SDK=$W/out/n347t/src-$H/native_sdk DARTFORGE_NATIVE_CACHE=$W/out/msg/cache; unset DARTFORGE_LIB
cd out/msg
for p in "$@"; do perl -e 'alarm 60; exec @ARGV' $D36/bin/dart $p.dart > $p.36 2>&1; perl -e 'alarm 60; exec @ARGV' $D314/bin/dart $p.dart > $p.314 2>&1
../../../tmp-main/bin/$H/dartforge compile-native $p.dart -o $p.exe --sdk $D36/lib $F > $p.log 2>&1 || grep -v -i warning $p.log | head -3
perl -e 'alarm 60; exec @ARGV' ./$p.exe > $p.our 2>&1; rm -f $p.exe
echo "== $p: 3.14 $(cmp -s $p.36 $p.314 && echo igual || echo difere), our $(cmp -s $p.36 $p.our && echo igual || echo difere)"; done
