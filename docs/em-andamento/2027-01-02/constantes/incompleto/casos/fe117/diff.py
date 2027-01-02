# forms whose verdict in PLACE differs from that in BASE, for 3.14.5; and 3.6.2 x 3.14.5
import json,sys
import os,re,glob
T={}; W=sys.argv[1]
exec(open(os.path.dirname(os.path.abspath(__file__))+"/forms.py").read().split("W=\"true")[0].split("FORMS=")[1].join(["FORMS=",""]))
def alive(p,t):
    L=open("%s/%s_%s.dart"%(W,p,t)).read().split("\n"); return [x!="//" for x in L[-len(FORMS)-2:-2]]
ps=sys.argv[3:]
b=alive(sys.argv[2],"3.14.5")
for p in ps:
    a=alive(p,"3.14.5"); o=alive(p,"3.6.2")
    print("==",p); 
    print("  accepted here only: ",[FORMS[n] for n in range(len(FORMS)) if a[n] and not b[n]])
    print("  refused here only: ",[FORMS[n] for n in range(len(FORMS)) if b[n] and not a[n]])
    print("  versions differ: ",[FORMS[n] for n in range(len(FORMS)) if o[n]!=a[n]])
