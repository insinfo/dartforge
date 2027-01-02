. /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/env.sh
cd /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/n20
for v in 3.6.2 3.14.5; do D=/Volumes/ssd_dock/tools/dart/$v/dart-sdk/bin/dart
perl -e 'alarm 60; exec @ARGV' $D run a.dart > a.vm.$v 2>&1; $D compile exe a.dart -o a.exe > log 2>&1 || cat log; perl -e 'alarm 20; exec @ARGV' ./a.exe > a.exe.$v 2>&1; done; rm -f a.exe
wc -l a.vm.* a.exe.*
