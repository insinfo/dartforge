cd /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/n20
for v in 3.6.2 3.14.5; do D=/Volumes/ssd_dock/tools/dart/$v/dart-sdk/bin/dart
for f in b c d e; do perl -e 'alarm 60; exec @ARGV' $D run $f.dart > $f.vm.$v 2>&1
rm -f w.exe; perl -e 'alarm 100; exec @ARGV' $D compile exe -o w.exe $f.dart > log 2>&1 || tail -3 log; perl -e 'alarm 20; exec @ARGV' ./w.exe > $f.exe.$v 2>&1; done; done; rm -f w.exe
