#!/bin/bash
K=target/tmp-macrust; . $K/ms/env.sh; cd target/tmp-macrust/h7/calls
R='globalThis.self=globalThis;require(process.argv[1])'
[ $(ls pages/*.js | wc -l) = 63 ] && [ $(ls hand/*.js | wc -l) = 28 ] || { echo "pages missing"; exit 1; }
for r in 1 2 3; do for f in pages/*.js hand/*.js; do b=$(basename $f .js); node -e "$R" ./$f | grep RunTime | sed "s/^/$b /"; done; done
rm -f chrome.jsonl; node chrome.mjs pages 3 chrome.jsonl; node chrome.mjs hand 3 chrome.jsonl
