cd /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/fe125/lst/an
for v in 3.6.2 3.14.5; do echo "== $v"; /Volumes/ssd_dock/tools/dart/$v/dart-sdk/bin/dart analyze --format=machine e.dart | awk -F'|' '{print tolower($3)" "$5" "$6" "$7}'; done
