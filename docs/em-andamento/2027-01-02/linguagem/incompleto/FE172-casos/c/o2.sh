cd /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/fe172/c
B=/Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-main/bin/2aa68f4ab; S=/Volumes/ssd_dock/tools/dart/3.6.2/dart-sdk
for f in "$@"; do for v in 3.6.2 3.14.5; do
o=$(perl -e 'alarm 60; exec @ARGV' /Volumes/ssd_dock/tools/dart/$v/dart-sdk/bin/dart run $f.dart 2>&1 | head -2 | tr '\n' ' ' | cut -c1-120); echo "$f $v | $o"; done
echo "   ours | $(DART_SDK=$S DARTFORGE_DART_SDK=$S DARTFORGE_SDK_LIB=$S/lib perl -e 'alarm 60; exec @ARGV' $B/dartforge run $f.dart 2>&1 | head -2 | tr '\n' ' ' | cut -c1-150)"; done
