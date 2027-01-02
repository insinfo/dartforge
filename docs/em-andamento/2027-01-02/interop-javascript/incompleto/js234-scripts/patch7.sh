cd target/tmp-macrust/h7/j234/t7n || exit 1
/usr/bin/python3 - <<'P'
import re
t=open('../js400.diff').read(); parts=re.split(r'(?m)^(?=diff --git )',t)
open('../js400.runtime.diff','w').write(''.join(p for p in parts if p.startswith('diff --git a/crates/emit_js/')))
P
patch -p1 -s < ../js400.runtime.diff && echo patched
