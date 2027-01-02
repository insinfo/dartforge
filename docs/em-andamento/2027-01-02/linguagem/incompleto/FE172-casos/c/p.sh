. /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/env.sh
cd /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/fe172/c
B=/Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-main/bin/2aa68f4ab
for f in e b; do rm -f x.js x.exe; perl -e 'alarm 60; exec @ARGV' $B/dartforge-jsprod $f.dart -O2 -o x.js 2>&1 | head -2; $NODE -r $L/t/js122/self.cjs x.js 2>&1 | head -3
perl -e 'alarm 60; exec @ARGV' $B/dartforge aot $f.dart x.exe 2>&1 | head -2; perl -e 'alarm 20; exec @ARGV' ./x.exe 2>&1 | head -3; done; rm -f x.js x.exe x.js.map
for f in v9 v10 v19 v6 v24 v4; do for v in 3.6.2 3.14.5; do S=/Volumes/ssd_dock/tools/dart/$v/dart-sdk; echo "-- $f $v"; perl -e 'alarm 60; exec @ARGV' $S/bin/dart analyze --format=machine $f.dart 2>/dev/null | cut -d'|' -f3,5,6,7; echo "   ours"; DART_SDK=$S DARTFORGE_DART_SDK=$S DARTFORGE_SDK_LIB=$S/lib $B/dartforge analyze --format=machine $f.dart 2>/dev/null | cut -d'|' -f3,5,6,7; done; done
