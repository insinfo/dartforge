# ref.sh: the official answers of the programs of native_classes.rs
cd "$(dirname "$0")"; . ../env.sh; P=p/crates/emit_js_production/tests/programs; mkdir -p ref
lim() { perl -e 'alarm 150; exec @ARGV' "$@"; }
for v in 3.6.2 3.14.5; do for l in 1 4; do while read n s c; do
lim /Volumes/DISK/tools/dart/$v/dart-sdk/bin/dart compile js -O$l --no-source-maps $P/$s -o ref/t.js > ref/log 2>&1 || { echo "$v $n not compiled"; continue; }
if [ -n "$c" ]; then lim $NODE -r ./$P/$c ref/t.js > ref/$n-$v-$l 2>&1; else lim $NODE ref/t.js > ref/$n-$v-$l 2>&1; fi; done <<L
classes native_classes.dart native_classes.cjs
fonts native_classes_fonts.dart native_classes_fonts.cjs
page foreign_page.dart foreign_page.cjs
lists foreign_lists.dart foreign_lists.cjs
values foreign_values/main.dart foreign_values/prelude.cjs
objects foreign_objects.dart
text native_object_text.dart native_object_text.cjs
host host_objects.dart host_objects.cjs
L
done; done; rm -f ref/t.js*
