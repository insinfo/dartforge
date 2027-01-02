import json,sys
T=json.load(open(sys.argv[1])); F=T.pop("_forms"); ps=list(T)
L=dict(zip("variable default initializer0 field0 creation relational constpat".split(),"vdifcrp"))
tools=list(T[ps[0]])
print("ends",{(p,t):T[p][t]["end"][:60] for p in ps for t in tools if T[p][t]["end"]!="ok"})
for n,f in enumerate(F):
    o=[]
    for t in tools: o.append("".join(L[p].upper() if str(n) in T[p][t]["why"] else "-" for p in ps))
    print("%-34s %s %s"%(f,"  ".join(o),(T["variable"]["3.14.5"]["why"].get(str(n),""))[:80]))
