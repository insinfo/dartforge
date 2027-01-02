. /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/env.sh; cd /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/fe172/c
B=/Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-main/bin/2aa68f4ab; n=0
while IFS= read -r line; do n=$((n+1)); printf '%s\n' "$line" > w.dart; echo "[$n] $(perl -e 'alarm 60; exec @ARGV' $B/dartforge run w.dart 2>&1 | grep -v '^ *^*$' | head -1 | sed 's/^.*w.dart//' | cut -c1-110)"; done < $1; rm -f w.dart
