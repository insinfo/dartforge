import re,json,sys,collections
key=json.load(open('pat/key.json')); e={}
for l in open(sys.argv[1]):
    m=re.search(r'p\.dart:(\d+):\d+: Error: (.*)',l)
    if m: e.setdefault(int(m[1])-1,m[2])
print(len(e),'lines with an error of',len(key)-1)
c=collections.Counter((key[k][0]) for k in e); print('by place',dict(c))
c=collections.Counter((key[k][1]) for k in e); print('by type',dict(c))
if len(sys.argv)>2:
    for k in list(e)[:int(sys.argv[2])]: print(key[k],e[k][:90])
