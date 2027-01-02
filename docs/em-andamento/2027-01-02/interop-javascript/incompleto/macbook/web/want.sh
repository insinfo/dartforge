#!/bin/bash
# want.sh OUT MODE PROGRAM.dart...: what each program must print, and its exit code. The reference is the Dart 3.6.2 of this machine:
# the VM and, in OUT.exe for MODE prod, `dart compile exe`, which differ in a few programs. Next to a program where the official answer is wrong there is the right
# one, NAME.expected.txt. A program with the line `// erro-de-compilacao` must be refused.
# Each runs twice: a program whose two runs differ (times, ports, process ids) goes to OUT.unstable and is not compared.
W=$(cd "$(dirname "$0")/.." && pwd); DART=$DISK/tools/dart/3.6.2/dart-sdk/bin/dart
O=$1; M=$2; shift 2; rm -rf "${O:?}" "${O:?}.exe" "$O.unstable"; mkdir -p "$O" "$O.exe"; : > "$O.unstable"
twice() { t=$1; shift; for i in 1 2; do "$W/watch.sh" 60 "$@" > "$t.$i" 2>/dev/null < /dev/null; echo "exit $?" >> "$t.$i"; done
  cmp -s "$t.1" "$t.2" || echo "$k" >> "$O.unstable"; mv "$t.1" "$t"; rm -f "$t.2"; }
for f in "$@"; do k=$(basename "${f%.dart}"); d=$(dirname "$f"); [ -d "$f" ] && { d=$f; f=$f/main.dart; }; cd "$d" || continue
  grep -q '^// erro-de-compilacao *$' "$f" && { echo "must be refused" > "$O/$k"; continue; }
  e=${f%.dart}.expected.txt; [ -f "$e" ] && { cat "$e"; echo "exit 0"; } > "$O/$k" && continue
  twice "$O/$k" "$DART" "$f"
  [ "$M" = prod ] && "$DART" compile exe -o "$O.bin" "$f" > /dev/null 2>&1 && twice "$O.exe/$k" "$O.bin"
done; rm -f "$O.bin"; echo "$(ls "$O" | wc -l | tr -d ' ') expected, $(wc -l < "$O.unstable" | tr -d ' ') unstable"
