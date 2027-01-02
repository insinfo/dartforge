# usage: r.sh COMPILER FILES
cd /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/fe172
B=$1; shift
for f in "$@"; do for v in 3.6.2 3.14.5; do S=/Volumes/ssd_dock/tools/dart/$v/dart-sdk
[ -s $f.$v.off ] || perl -e 'alarm 100; exec @ARGV' $S/bin/dart analyze --format=machine $f.dart 2>/dev/null | cut -d'|' -f3,5,6,7,8 | sort -t'|' -k2n -k3n > $f.$v.off
DART_SDK=$S DARTFORGE_DART_SDK=$S DARTFORGE_SDK_LIB=$S/lib perl -e 'alarm 100; exec @ARGV' /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-main/bin/$B/dartforge analyze --format=machine $f.dart 2>/dev/null | cut -d'|' -f3,5,6,7,8 | sort -t'|' -k2n -k3n > $f.$v.$B
echo "== $f $v: $(wc -l < $f.$v.off) official, $(diff $f.$v.off $f.$v.$B | grep -c '^[<>]') differ"; done; done
