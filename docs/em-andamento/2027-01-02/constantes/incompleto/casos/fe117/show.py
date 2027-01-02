import json,sys
T=json.load(open(sys.argv[1])); F=T.pop("_forms")
for p in sys.argv[2:] or T:
    t=T[p]; print("==",p,{k:v["end"][:80] for k,v in t.items()})
    for n,f in enumerate(F):
        a,b,c,d=[t[k]["why"].get(str(n)) for k in ("3.6.2","3.14.5","exe","js")]
        x="".join("-" if z is None else "R" for z in (a,b,c,d))
        print("  %s%s %-32s %s%s"%(x," *" if not(x[1]==x[2]==x[3]) else "  ",f,(b or a or "")[:70],"   || ours: "+(c or d)[:80] if (c or d) and x[1]!=x[2] else ""))
