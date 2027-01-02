import re,sys,collections
def rd(f): 
    d={}
    for l in open(f):
        if ' => ' in l: k,v=l.rstrip('\n').rsplit(' => ',1) if l.count(' => ')==1 else l.rstrip('\n').split(' => !',1) if ' => !' in l else l.rstrip('\n').rsplit(' => ',1); d[k]=('!' if ' => !' in l else '')+v.lstrip('!')
    return d
def kind(v):
    m=re.match(r'!(\S+) (.*?)(  \| .*)?$',v)
    return ('!'+m[1]+(m[3] or '')) if m else v
d,o,vm=rd(sys.argv[1]),rd(sys.argv[2]),rd(sys.argv[3])
real=[k for k in d if kind(d[k])!=kind(o.get(k,''))]; text=[k for k in d if d[k]!=o.get(k) and k not in real]
print('kind or value',len(real),'text only',len(text))
for k in real: print(k[:110],'\n   dart2js',d[k][:150],'\n   ours   ',o.get(k,'')[:150],'\n   VM     ',vm.get(k,'')[:150])
t=collections.Counter((re.sub(r'\d+','N',d[k].split('  |')[0][:130]),re.sub(r'\d+','N',o[k].split('  |')[0][:110])) for k in text)
for (a,b),n in t.most_common(70): print(n,'\n   dart2js',a,'\n   ours   ',b)
