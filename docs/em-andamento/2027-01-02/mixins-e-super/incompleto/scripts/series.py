# Sequence editor: puts the commits of the series in the order of the specifications.
import sys,re
O='FE175 FE178 JS395'.split()
p=sys.argv[1]; L=[l for l in open(p) if re.match(r'(pick|fixup) ',l)]
n=lambda l:re.sub(r'^.*# |^(pick|fixup) \S+ ','',l.strip()).replace('fixup! ','')
L=[l for l in L if n(l) in O]
L.sort(key=lambda l:(O.index(n(l)),'fixup' in l))
open(p,'w').writelines(re.sub(r'^pick (\S+) (# )?fixup! ',r'fixup \1 \2',l) for l in L)
