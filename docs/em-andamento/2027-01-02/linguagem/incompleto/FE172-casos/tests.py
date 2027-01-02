c="../fe172/c/"; d="crates/emit_js/tests/rejection/"
rd=lambda f:[x.replace(" @@ ","\n") for x in open(c+f).read().split("\n") if x]
new,ex,ex2,newer=rd("new.txt"),rd("ex.txt"),rd("ex2.txt"),rd("newer.txt")
def add(f,items):
    s=open(d+f).read(); assert s.endswith("\n")
    for v,p in items: s+="=== %s\n%s\n"%(v,p)
    open(d+f,"w").write(s)
bad=[1,2,3,4,6,7,8,9,10,11,14,17]
it=[("refused 2" if i==10 else "refused 1",new[i-1]) for i in bad]+[("accepted",new[i-1]) for i in (12,13,15,16)]
it+=[("refused 1",ex[i-1]) for i in (2,9,10,11,12,13,14,15,16)]+[("accepted",ex[i-1]) for i in (1,3,4,5,6,7,8)]
it+=[("refused 1",ex2[i-1]) for i in (3,8,10)]+[("accepted",ex2[i-1]) for i in (1,2,4,5,6,7,9,11)]
add("cfe_3_6_2.txt",it)
add("cfe_3_14_5.txt",[("refused 1",ex[i-1]) for i in (1,3,6,8)]+[("refused 1",ex2[i-1]) for i in (4,5,11)])
add("newer_syntax_3_14_5.txt",[("refused 1",newer[i-1]) for i in (1,3,5,7,10)]+[("accepted",newer[i-1]) for i in (2,4,6,8,9)])
