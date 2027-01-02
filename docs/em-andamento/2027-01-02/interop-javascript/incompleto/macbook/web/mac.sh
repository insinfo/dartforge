#!/bin/bash
# mac.sh BROWSER URL SECONDS: runs on the MacBook; ends when ~/dfwork/web/stop appears.
cd ~/dfwork/web || exit 1
rm -rf stop profile; mkdir profile
case $1 in
chrome) "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless --disable-gpu --no-first-run --no-default-browser-check \
  --use-mock-keychain --disable-background-networking --disable-component-update --disable-sync --user-data-dir="$PWD/profile" \
  --lang=en-US --window-size=1000,800 --remote-debugging-port=0 "$2" & ;;
firefox) printf '%s\n' 'user_pref("app.update.enabled", false);' 'user_pref("app.update.auto", false);' 'user_pref("app.normandy.enabled", false);' \
  'user_pref("toolkit.telemetry.enabled", false);' 'user_pref("datareporting.policy.dataSubmissionEnabled", false);' \
  'user_pref("browser.shell.checkDefaultBrowser", false);' 'user_pref("intl.accept_languages", "en-US");' > profile/user.js
  /Applications/Firefox.app/Contents/MacOS/firefox -headless -no-remote -profile "$PWD/profile" "$2" & ;;
webkit) # the engine Safari 11.1.2 loads, not the older one of the system
  clang -fobjc-arc -O1 -framework Cocoa -framework WebKit wkhost.m -o wkhost || exit 1
  DYLD_VERSIONED_FRAMEWORK_PATH=/System/Library/StagedFrameworks/Safari ./wkhost "$2" "$3" & ;;
esac
p=$!
for ((i = 0; i < $3; i++)); do [ -e stop ] && break; kill -0 $p 2>/dev/null || { echo "browser exited early"; break; }; sleep 1; done
kill $p 2>/dev/null; sleep 2; kill -9 $p 2>/dev/null; wait $p; echo "exit $?"
rm -rf profile stop
