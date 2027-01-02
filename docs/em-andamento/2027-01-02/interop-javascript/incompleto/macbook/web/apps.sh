#!/bin/bash
# apps.sh NGX_NEXT_COPY WWW: compiles the four e2e apps with dart2js -O4 and with the dartforge of bin/
# (production, the same for old browsers, and development), as the e2e harness does. Run through heavy.sh.
W=$(cd "$(dirname "$0")/.." && pwd); SDK=$DISK/tools/dart/3.6.2/dart-sdk; B=$W/bin/aarch64-apple-darwin
export DARTFORGE_SDK_LIB=$SDK/lib DARTFORGE_DART_SDK_JS=runtime/ddc/dart_sdk.js
for a in showcase forms router extras; do cd "$1/e2e/apps/$a" || exit 1; D=; [ $a = extras ] && D=-Dngx.locale=fr
  for v in ${V:-dart2js-prod dart2js-dev dartforge-prod dartforge-legacy dartforge-dev}; do O=$2/$a/$v; rm -rf "$O"; mkdir -p "$O"
    tag='<script defer src="/main.dart.js"></script>'
    case $v in
    dart2js-prod) "$SDK/bin/dart" compile js $D -Dngx.prod=true -O4 -o "$O/main.dart.js" web/main.dart ;;
    dart2js-dev) "$SDK/bin/dart" compile js $D -O1 --enable-asserts -o "$O/main.dart.js" web/main.dart ;;
    dartforge-prod) "$B/dartforge-jsprod" -O4 $D -Dngx.prod=true --packages .dart_tool/package_config.json -o "$O/main.dart.js" web/main.dart ;;
    dartforge-legacy) "$B/dartforge-jsprod" -O4 --legacy-browsers $D -Dngx.prod=true --packages .dart_tool/package_config.json -o "$O/main.dart.js" web/main.dart ;;
    dartforge-dev) tag='<script type="module" src="/main.mjs"></script>'; "$B/dartforge" compile-js $D --packages .dart_tool/package_config.json -o "$O" web/main.dart ;;
    esac > "$O.log" 2>&1 || { echo "$a $v failed"; tail -3 "$O.log"; }
    rm -f "$O"/*.map "$O"/*.deps
    (cd web && find . -type f ! -name '*.dart' ! -name '*.scss' ! -name '*.sass' ! -name index.html | cpio -pdm "$O" 2>/dev/null)
    python3 - web/index.html "$O/index.html" "$tag" <<'P'
import sys
s = open(sys.argv[1]).read(); assert "<!--e2e:scripts-->" in s
open(sys.argv[2], "w").write(s.replace("<!--e2e:scripts-->", sys.argv[3], 1))
P
  done; done; echo "$(du -sh "$2" | cut -f1) APPS-DONE"
