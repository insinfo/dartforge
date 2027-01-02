cd /Volumes/DISK/MyRustProjects/dartforge/target/tmp-fuzz/hunt; i=0; while IFS= read -r p; do i=$((i+1)); printf 'import "dart:async"; T f<T>(T x) => x; class A<T> {}\nbool g(Object? o) => %s;\nvoid main() { print(g(f)); }\n' "$p" > t/rr.dart
v=$(/Volumes/DISK/tools/dart/3.6.2/dart-sdk/bin/dart t/rr.dart 2>&1 | head -1 | cut -c1-90); o=$(../../tmp-main/bin/bc56af415/dartforge-jsprod t/rr.dart -o o/rr.js 2>&1 | grep -m1 rror | sed 's/.*Error/Error/' | cut -c1-90); echo "$p | VM: $v | ours: ${o:-accepts}"; done <<'L'
switch (o) { FutureOr<num>? _ => true, _ => false }
switch (o) { A<num>? _ => true, _ => false }
switch (o) { A<num>? x => true, _ => false }
switch (o) { A<num> _ => true, _ => false }
switch (o) { A<A<num>>? _ => true, _ => false }
switch (o) { A<num?>? _ => true, _ => false }
switch (o) { A<num>? _ when true => true, _ => false }
switch (o) { final A<num>? x => true, _ => false }
switch (o) { num? _ => true, _ => false }
switch (o) { Map<String, int>? _ => true, _ => false }
switch (o) { (A<num>? _, int _) => true, _ => false }
switch (o) { [A<num>? _] => true, _ => false }
switch (o) { A<num>? _ || int _ => true, _ => false }
switch (o) { (T, int) Function<T>(T) _ => true, _ => false }
switch (o) { (int, int) Function(int) _ => true, _ => false }
switch (o) { final (int, int) Function(int) _ => true, _ => false }
switch (o) { (int, int)? Function(int) _ => true, _ => false }
switch (o) { ((int, int) Function(int) x, int y) => true, _ => false }
L
