# Puts the code part of each diff at the end of its specification.
set -e
H=/Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-hunt; cd $H/fichas
put() { f=$1; shift
  /usr/bin/python3 -I - "$f" "$@" <<'Q'
import sys,re
f,ids=sys.argv[1],sys.argv[2:]; s=open(f,encoding='utf-8').read()
s=s.split('\n## 10. ')[0].rstrip('\n')+'\n\n## 10. O diff\n\nSó o código e os testes em Rust; os casos e a linha de `docs/PENDENCIAS.md` estão no arquivo `.diff`.\n'
for i in ids:
    d=open(i+'.diff',encoding='utf-8').read(); out=''
    for part in re.split(r'(?m)^(?=diff --git )',d):
        if part.startswith('diff --git a/crates'): out+=re.sub(r'(?m)^(diff --git|index) .*\n','',part)
    s+='\n'+i+':\n\n```diff\n'+out+'```\n'
open(f,'w',encoding='utf-8').write(s)
Q
}
 put N354.md N354;  put JS282-JS287.md JS282; put JS283-JS284-JS288.md JS283;  put JS271.md JS271; put N311.md N311;  put N299.md N299;  put N313-N314.md N313 N314
for f in JS356:JS356 JS348:JS348B N373:N373 N388:N388 N340:N340 N352:N352 JS339:JS339; do [ -f ${f%%:*}.md ] && put ${f%%:*}.md ${f##*:}; done; true
put JS365-JS366.md JS366 JS365; put FE142.md FE142
put JS339-JS340-JS341-JS359.md JS339 JS340 JS359
put N411.md N411
put JS379.md JS379
put N365-N339.md N365
put JS387.md JS387
put JS388.md JS388
put JS389.md JS389
put FE161.md FE161
put JS392.md JS392

[ -f JS397.md ] && put JS397.md JS397
[ -f FE166.md ] && put FE166.md FE166; true
[ -f N442.md ] && put N442.md N442
[ -f JS394.md ] && put JS394.md JS394
[ -f JS395.md ] && put JS395.md JS395; true
[ -f FE175.md ] && put FE175.md FE175; true
[ -f FE178.md ] && put FE178.md FE178; true
