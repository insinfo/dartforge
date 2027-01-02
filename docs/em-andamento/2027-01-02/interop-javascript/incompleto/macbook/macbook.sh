#!/bin/bash
# macbook.sh: sends dartforge work to the old MacBook (ssh $MACBOOK, macOS 10.11, Core 2 Duo), runs it there and
# brings the results back to results/. Only ~/dfwork is touched on the MacBook.
#
#   macbook.sh build            both architectures of the compilers, from src/ (goes through heavy.sh)
#   macbook.sh probe            the minimal Rust program
#   macbook.sh js [prod|dev]    corpus/js compiled there and here, JavaScript compared byte by byte
#   macbook.sh native FILE...   programs cross compiled here to macos-x64, run there, output compared with the Dart VM
#   macbook.sh aot prod|dev FILE...  the same compiled, linked and run on the MacBook itself (MacPorts llvm-22);
#                               FILE is inside src/corpus/native or src/corpus/js
#   macbook.sh web [BROWSER...] the ngx_next flows in www/ (chrome firefox webkit), DOM compared with this machine's Chrome
#   macbook.sh corpus [BROWSER...]  corpus/js compiled here and run in the browsers, for firefox and webkit with
#                               --legacy-browsers; A=<directory of the binaries of this machine>, SRC=<their tree>
#   macbook.sh clean            removes what this script created in ~/dfwork
#
# To test another tree, replace src/ and run build again; aot also takes SRC=<tree> X=<directory of its x86_64 binaries>.
export DARTFORGE_HEAP_MAX_MB=${DARTFORGE_HEAP_MAX_MB:-256}
set -u
W=$(cd "$(dirname "$0")" && pwd); R=$W/results; X=${X:-$W/bin/x86_64-apple-darwin}; SRC=${SRC:-$W/src}; A=${A:-$W/bin/aarch64-apple-darwin}
HEAVY=${HEAVY:-$TMP/heavy.sh}; [ -x "$HEAVY" ] || HEAVY=env
SDK=$DISK/tools/dart/3.6.2/dart-sdk; DDC=${DDC:-runtime/ddc/dart_sdk.js}
M=$MACBOOK; TAG=${TAG:-}; WWW=${WWW:-$W/www}
# Firefox 78 and the engine of Safari 11 do not parse the default output: they get that of --legacy-browsers.
variants() { [ -n "${VARIANTS:-}" ] && { echo "$VARIANTS"; return; }
  case $1 in reference) p=dartforge-prod,dartforge-legacy ;; chrome) p=dartforge-prod ;; *) p=dartforge-legacy ;; esac; echo "dart2js-prod,dart2js-dev,$p,dartforge-dev"; }
cmd=${1:-}; [ $# -gt 0 ] && shift
case $cmd in
build) "$HEAVY" "$W/build.sh" 2>&1 | tee "$R/build.log" | tail -3 ;;
probe)
  MACOSX_DEPLOYMENT_TARGET=10.12 rustc +1.98.1 -O --edition 2024 --target x86_64-apple-darwin -C link-arg="$W/shim/compat1011.o" -o "$W/probe/probe-shim" "$W/probe/probe.rs" || exit 1
  ssh $M 'mkdir -p ~/dfwork/probe' && scp -q "$W/probe/probe-shim" $M:dfwork/probe/ && ssh $M '~/dfwork/probe/probe-shim; echo "exit $?"' ;;
js)
  ssh $M 'mkdir -p ~/dfwork/js/bin ~/dfwork/js/sdk ~/dfwork/js/corpus'
  rsync -a "$X/" "$W/web/jsrun.sh" $M:dfwork/js/bin/
  rsync -a --delete --exclude='*.dill' --exclude='dev_compiler' "$SDK/lib" "$SDK/version" $M:dfwork/js/sdk/
  rsync -a "$DDC" $M:dfwork/js/dart_sdk.js; rsync -a --delete "$W/src/corpus/js" $M:dfwork/js/corpus/
  for m in ${@:-prod dev}; do
    echo "$m, MacBook: $(ssh $M 'cd ~/dfwork/js && caffeinate -i bash bin/jsrun.sh $PWD/bin $PWD/sdk/lib $PWD/dart_sdk.js $PWD/corpus/js $PWD/out-'$m $m)"
    rm -rf "$R/js-there-$m"; rsync -a $M:dfwork/js/out-$m/ "$R/js-there-$m/"
    echo "$m, here: $("$HEAVY" bash "$W/web/jsrun.sh" "$A" "$SDK/lib" "$DDC" "$W/src/corpus/js" "$R/js-here-$m" $m 2>/dev/null)"
    # The JavaScript names its sources by absolute file: URI; the corpus folder is the only thing allowed to differ.
    LC_ALL=C find "$R/js-here-$m" "$R/js-there-$m" -type f -exec sed -i '' -e "s#$W/src/corpus/#/CORPUS/#g" -e 's#~/dfwork/js/corpus/#/CORPUS/#g' {} +
    diff -rq "$R/js-here-$m" "$R/js-there-$m" > "$R/js-diff-$m.txt"
    echo "$m: $(cd "$R/js-here-$m" && find . -type f -name '*js' | wc -l | tr -d ' ') JavaScript files, $(wc -l < "$R/js-diff-$m.txt" | tr -d ' ') differences (results/js-diff-$m.txt)"
  done ;;
native)
  "$HEAVY" bash "$W/web/natbuild.sh" "$R/native" "$@" || exit 1
  ssh $M 'mkdir -p ~/dfwork/native'; rsync -a --delete "$R/native/bin" "$W/watch.sh" "$W/web/natrun.sh" $M:dfwork/native/
  ssh $M 'caffeinate -i bash ~/dfwork/native/natrun.sh ~/dfwork/native'
  rm -rf "$R/native/got"; rsync -a $M:dfwork/native/got "$R/native/"
  same=0; for f in "$R"/native/want/*; do k=$(basename "$f"); if cmp -s "$f" "$R/native/got/$k"; then same=$((same + 1)); else echo "differs: $k: $(diff "$f" "$R/native/got/$k" | sed -n 2,3p | cut -c1-140 | tr '\n' ' ')"; fi; done
  echo "$same of $(ls "$R/native/want" | wc -l | tr -d ' ') equal to the Dart VM" ;;
aot)
  m=$1; shift; RT=$(ls -td "$W"/cargo/x86_64-apple-darwin/release/build/dartforge-emit-native-*/out 2> /dev/null | head -1)
  [ -n "$RT" ] || echo "no build of the runtime here: the one that is already there is used, and must be of the same tree"
  ssh $M 'mkdir -p ~/dfwork/aot/runtime ~/dfwork/aot/toolchain ~/dfwork/aot/corpus ~/dfwork/js/bin ~/dfwork/js/sdk'
  rsync -a "$X/" $M:dfwork/js/bin/; rsync -a --exclude='*.dill' --exclude='dev_compiler' "$SDK/lib" "$SDK/version" $M:dfwork/js/sdk/
  rsync -a "$W/mac-toolchain/" "$W/shim/compat1011.o" $M:dfwork/aot/toolchain/; [ -z "$RT" ] || rsync -a "$RT"/dartforge_*.a $M:dfwork/aot/runtime/
  rsync -a --delete "$SRC/native_sdk" $M:dfwork/aot/; rsync -a --delete "$SRC/corpus/native" "$SRC/corpus/js" $M:dfwork/aot/corpus/
  rsync -a "$W/watch.sh" "$W/web/macaot.sh" $M:dfwork/aot/
  bash "$W/web/want.sh" "$R/want-aot$TAG" $m "$@"
  ssh $M "caffeinate -i bash ~/dfwork/aot/macaot.sh out-$m$TAG $m $(for f in "$@"; do printf '%s ' "corpus/${f#"$SRC/corpus/"}"; done)"
  rm -rf "$R/aot-$m$TAG"; rsync -a --exclude=bin $M:dfwork/aot/out-$m$TAG/ "$R/aot-$m$TAG/"
  python3 "$W/web/aotcmp.py" "$R/want-aot$TAG" "$R/aot-$m$TAG/got" ;;
web)
  P="__driver.html?timeout=${TIMEOUT:-90000}&variants="
  bash "$W/web/local.sh" "$WWW" "$R/web$TAG-reference" "$P$(variants reference)" > /dev/null; python3 "$W/web/show.py" "$R/web$TAG-reference" | grep TOTAL
  for b in ${@:-chrome firefox webkit}; do echo "== $b"; bash "$W/web/remote.sh" $b "$WWW" "$R/web$TAG-$b" "$P$(variants $b)"; python3 "$W/web/show.py" "$R/web$TAG-$b" "$R/web$TAG-reference" | tee "$R/web$TAG-$b.txt" | grep -E 'FAIL|DOM|TOTAL|browser|skipped|timeout'; done ;;
corpus)
  for s in prod legacy; do echo "$s: $("$HEAVY" bash "$W/web/jsrun.sh" "$A" "$SDK/lib" "$DDC" "$SRC/corpus/js" "$R/corpus-js-$s" $s 2>/dev/null)"; done
  bash "$W/web/corpusprep.sh" "$WWW/_corpus" prod="$R/corpus-js-prod" legacy="$R/corpus-js-legacy"
  bash "$W/web/local.sh" "$WWW" "$R/corpus-reference" "__corpus.html?set=prod" > /dev/null
  for b in ${@:-chrome firefox webkit}; do s=legacy; [ $b = chrome ] && s=prod; bash "$W/web/remote.sh" $b "$WWW" "$R/corpus-$b" "__corpus.html?set=$s&quiet=${QUIET:-1500}"
    echo "== $b ($s)"; python3 "$W/web/corpuscmp.py" "$R/corpus-$b" "$R/corpus-reference" $b | tee "$R/corpus-$b.txt"; done ;;
clean) ssh $M 'cd ~/dfwork && rm -rf probe js native web aot' ;;
*) sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'; exit 2 ;;
esac
