#!/bin/bash
# local.sh WWW RESULTS PAGE: the driver in this machine's Chrome (reference run).
W=$(cd "$(dirname "$0")/.." && pwd); P=8791; rm -rf "$2"
python3 "$W/web/server.py" $P "$1" "$2" & S=$!
sleep 1; D=$(mktemp -d "$W/chrome.XXXX")
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu --no-first-run --use-mock-keychain --disable-background-networking \
  --user-data-dir="$D" --lang=en-US --window-size=1000,800 "http://127.0.0.1:$P/$3" > /dev/null 2>&1 & C=$!
wait $S; kill $C; wait $C 2>/dev/null; sleep 1; rm -rf "$D"
