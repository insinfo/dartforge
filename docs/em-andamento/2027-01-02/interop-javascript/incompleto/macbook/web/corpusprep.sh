#!/bin/bash
# corpusprep.sh DEST SET=JS_OUT...: DEST/SET (prod; legacy, from --legacy-browsers), the files as compiled, with its list.json.
D=$1; shift; rm -rf "${D:?}"; mkdir -p "$D"
for a in "$@"; do s=${a%%=*}; list=; for d in "${a#*=}"/*/; do k=$(basename "$d"); [ -f "$d/main.js" ] || continue
  mkdir -p "$D/$s/$k"; cp "$d"/*.js "$D/$s/$k/"; list="$list,\"$k\""; done; echo "[${list#,}]" > "$D/$s/list.json"; done
