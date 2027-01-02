f=$1; rm -rf "$PWD/prof.$2"; mkdir "$PWD/prof.$2"; node --cpu-prof --cpu-prof-dir=$PWD/prof.$2 -e "globalThis.self=globalThis; require('$PWD/$f')"; python3 - $PWD/prof.$2 <<'P'
import json,sys,glob,collections
j=json.load(open(glob.glob(sys.argv[1]+'/*')[0])); n={x['id']:x for x in j['nodes']}; c=collections.Counter()
for s,d in zip(j['samples'],j['timeDeltas']): c[n[s]['callFrame']['functionName']+':'+str(n[s]['callFrame']['lineNumber']+1)]+=d
t=sum(c.values()); print(t//1000,'ms')
for k,v in c.most_common(22): print('%5.1f%%'%(100*v/t),k)
P
