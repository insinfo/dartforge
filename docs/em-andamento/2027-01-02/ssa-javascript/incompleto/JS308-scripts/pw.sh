#!/bin/bash
# pw.sh ENGINES VARIANTS ROUNDS: least time per operation of o2, over the last variant
cd @ROOT@/target/tmp-js-ssa/out/modp; N=../nodes; F=../await/fin; T=$(mktemp -d)
run() { case $1 in jsc) /System/Library/Frameworks/JavaScriptCore.framework/Versions/A/Helpers/jsc $F/jsc-pre.js $2;; sm*) $N/sm-${1#sm}/js -f $F/sm-pre.js -f $2;; node) node -e "globalThis.self=globalThis; require('./$2')";; chrome) node ../await/j140/chrome.mjs $2;; *) $N/d-$1/*/bin/node -e "globalThis.self=globalThis; if (!globalThis.performance) globalThis.performance=require('perf_hooks').performance; require('./$2')";; esac; }
for e in $1; do for k in $(seq $3); do for v in $2; do run $e ${P:-o2}-$v.js > $T/$v.$k 2>&1; grep -q DONE $T/$v.$k || { echo "$e $v FAILED"; grep -im1 error $T/$v.$k | cut -c1-200; }; done; done
/usr/bin/python3 -I - "$e" "$T" "$2" <<'P'
import sys,glob,re
e,T,V=sys.argv[1:]; V=V.split(); R={}; O={}
for v in V:
    for f in glob.glob(f'{T}/{v}.*'):
        for m in re.finditer(r'^(\w+) (\S+) (\d+)$',open(f).read(),re.M): R.setdefault(m[1],{}).setdefault(v,[]).append(int(m[3])); O.setdefault(m[1],set()).add(m[2])
print(e,'(us; over',V[-1]+')')
for p,r in R.items(): print('  %-5s'%p,' '.join('%s %5d %5.2f'%(v,min(r[v]),min(r[v])/max(1,min(r[V[-1]]))) for v in V if v in r),'' if len(O[p])==1 else 'DIFFERENT')
P
rm -f /private/tmp/none; done
