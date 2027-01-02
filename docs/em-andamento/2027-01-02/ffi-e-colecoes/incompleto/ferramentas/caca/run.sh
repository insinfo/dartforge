# run.sh SHA NAME...: our production compiler at each level against dart2js 3.6.2 (-O1 and -O4) and the VM
cd /Volumes/DISK/MyRustProjects/dartforge/target/tmp-fuzz; . ./env.sh; cd hunt; B=../../tmp-main/bin/$1/dartforge-jsprod; shift; export DARTFORGE_CACHE_DIR=$PWD/cache; D=/Volumes/DISK/tools/dart
lim() { perl -e 'alarm 150; exec @ARGV' "$@"; }
js() { { echo 'globalThis.self=globalThis;'; cat $1; } > r.$$.js; lim $NODE $PRE r.$$.js > $2 2>&1; rm -f r.$$.js; }
for n in "$@"; do PRE=; [ -f t/$n.cjs ] && PRE="-r ./t/$n.cjs"
for l in 1 4; do [ -f o/$n.d$l ] || { lim $D/3.6.2/dart-sdk/bin/dart compile js -O$l --no-source-maps -o o/$n.js t/$n.dart > o/$n.log 2>&1 && js o/$n.js o/$n.d$l || { echo "$n dart2js -O$l refuses"; grep -m4 rror o/$n.log; }; rm -f o/$n.js*; }; done
[ -n "$PRE" ] || [ -f o/$n.vm ] || lim $D/3.6.2/dart-sdk/bin/dart t/$n.dart > o/$n.vm 2>&1
cmp -s o/$n.d1 o/$n.d4 || echo "$n dart2js -O1 and -O4 differ: $(diff o/$n.d1 o/$n.d4 | grep -c '^<')"
[ -f o/$n.vm ] && { cmp -s o/$n.d1 o/$n.vm || echo "$n VM and dart2js differ: $(diff o/$n.d1 o/$n.vm | grep -c '^<')"; }
for l in 1 2 3 4; do for s in 0 1; do DARTFORGE_JSPROD_SSA=$s lim $B t/$n.dart -O$l -o o/$n.js > o/$n.log 2>&1 || { echo "$n -O$l ssa=$s refused"; grep -m3 rror o/$n.log; continue; }
js o/$n.js o/$n.o$l$s; r=d1; [ $l -gt 2 ] && r=d4; cmp -s o/$n.$r o/$n.o$l$s && echo "$n -O$l ssa=$s ok $(wc -l < o/$n.$r)" || { echo "$n -O$l ssa=$s DIFF $(diff o/$n.$r o/$n.o$l$s | grep -c '^[<>]')"; diff o/$n.$r o/$n.o$l$s | head -${MAX:-6}; }; rm -f o/$n.js*; done; done; done
