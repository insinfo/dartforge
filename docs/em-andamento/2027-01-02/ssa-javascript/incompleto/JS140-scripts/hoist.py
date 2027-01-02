import re,sys
s=open(sys.argv[1]).read(); names={}
def r(m):
    k=m[1]; n=names.setdefault(k,"t$T%d"%len(names)); return "(%s ?? t$R(%s))"%(n,k)
m=re.search(r'^"dartforge:sdk-end";',s,re.M)
i=m.start() if m else s.index("var L$"); j=s.index("\n",s.index("t$R = r =>"))
t=s[:j]+re.sub(r't\$R\(("(?:[^"\\]|\\.)*")\)',r,s[j:i])+"\nvar "+",\n".join("%s = t$R(%s)"%(n,k) for k,n in names.items())+";\n"+s[i:]
open(sys.argv[2],"w").write(t); print(len(names))
