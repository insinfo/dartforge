. /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/env.sh
cd /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/fe172/c
B=/Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-main/bin/2aa68f4ab
for f in "$@"; do for v in 3.6.2 3.14.5; do S=/Volumes/ssd_dock/tools/dart/$v/dart-sdk
o=$(perl -e 'alarm 60; exec @ARGV' $S/bin/dart run $f.dart 2>&1 | grep -v '^ *^*$' | head -2 | tr '\n' ' ' | cut -c1-110)
echo "$f $v | $o"; done; done
