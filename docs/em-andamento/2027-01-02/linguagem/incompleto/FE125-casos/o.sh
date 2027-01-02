. /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/env.sh
cd /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/fe125/lst/an
for v in 3.6.2 3.14.5; do S=/Volumes/ssd_dock/tools/dart/$v/dart-sdk; echo "== $v"; for f in e.dart types_tested_in_constants.dart; do DART_SDK=$S DARTFORGE_DART_SDK=$S DARTFORGE_SDK_LIB=$S/lib perl -e 'alarm 100; exec @ARGV' /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-main/bin/bc56af415/dartforge analyze $f | cut -c1-170; done; done
