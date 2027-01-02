#!/bin/bash
# matrix.sh WWW_MATRIX WWW: the four e2e apps for every -O level with SSA off (s0) and on (s1), as compiled by
# syntax/build.sh (f<level>s<ssa>), and a copy of each with only the syntax lowered and globalThis defined (-gt).
# Also _corpus/parse: one program per app and configuration that only asks the browser to parse every file.
W=$(cd "$(dirname "$0")/.." && pwd); O=$W/syntax/out/apps
ES=editors/vscode/node_modules/@esbuild/darwin-arm64/bin/esbuild
low() { "$ES" --target=safari11,firefox78 --minify-whitespace --log-level=error; }
rm -rf "$1"; mkdir -p "$1/_corpus/parse"; names=
for a in showcase forms router extras synth100 synth1000; do
  for v in d14-4 f1s0 f1s1 f2s0 f2s1 f3s0 f3s1 f4s0 f4s1; do p=$1/_corpus/parse/$a-$v; mkdir -p "$p"; cp "$O/$a/$v"/*.js "$p/"; (cd "$p" && for f in *.js; do mv "$f" "x-$f"; done)
    list=$(cd "$p" && ls | sed 's/.*/"&"/' | paste -sd, -); names="$names\"$a-$v\","
    cat > "$p/main.js" <<J
(function () { var ok = 0, bad = '', files = [$list];
  files.forEach(function (f) { var r = new XMLHttpRequest(); r.open('GET', '/__corpus/parse/$a-$v/' + f, false); r.send();
    if (r.status !== 200) { bad = bad || f + ' status ' + r.status; return; }
    try { new Function(r.responseText); ok++; } catch (e) { bad = bad || String(e); } });
  console.log(ok + ' of ' + files.length + ' parse' + (bad ? '; ' + bad : '')); })();
J
    case $a in synth*) continue ;; esac; [ $v = d14-4 ] && continue
    for g in $v $v-gt; do d=$1/$a/$g; mkdir -p "$d"; cp -R "$2/$a/dartforge-prod/." "$d/"; rm -f "$d"/main.dart.js*
      sed 's#/main.dart.js#/main.js#' "$2/$a/dartforge-prod/index.html" > "$d/index.html"
      for f in "$O/$a/$v"/*.js; do b=$(basename "$f"); if [ $g = $v ]; then cp "$f" "$d/$b"; else { [ $b = main.js ] && echo 'self.globalThis=self;'; low < "$f"; } > "$d/$b" || exit 1; fi; done; done
  done
  case $a in synth*) ;; *) cp -R "$2/$a/dart2js-prod" "$1/$a/" ;; esac
done
echo "[${names%,}]" > "$1/_corpus/parse/list.json"; du -sh "$1"
