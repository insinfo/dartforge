#!/bin/bash
# lower.sh WWW: adds dartforge-lowered, the production output with only its syntax lowered (diagnosis).
for a in showcase forms router extras; do s=$1/$a/dartforge-prod; d=$1/$a/dartforge-lowered; rm -rf $d; mkdir -p $d; cp $s/* $d/
for f in $s/*.js; do editors/vscode/node_modules/@esbuild/darwin-arm64/bin/esbuild --target=safari11,firefox78 --minify-whitespace --log-level=warning < $f > $d/$(basename $f) || exit 1; done
echo "$a $(cat $s/*.js | wc -c) -> $(cat $d/*.js | wc -c) bytes; gzip $(cat $s/*.js | gzip -9 | wc -c) -> $(cat $d/*.js | gzip -9 | wc -c); dart2js $(cat $1/$a/dart2js-prod/*.js | wc -c)"; done
# dartforge-lowered-gt: the same with globalThis defined first, the next thing Safari 11 misses.
for a in showcase forms router extras; do d=$1/$a/dartforge-lowered-gt; rm -rf "$d"; cp -R "$1/$a/dartforge-lowered" "$d"
  { echo "self.globalThis=self;"; cat "$1/$a/dartforge-lowered/main.dart.js"; } > "$d/main.dart.js"; done
