import re,sys
t=open(sys.argv[1]).read(); e=open(sys.argv[2]).read().split('\n')
for g in re.split(r'\n-- ',t)[1:]:
    h,_,b=g.partition('\n'); b=[l[3:] for l in b.split('\n')]
    while b and not b[-1]: b.pop()
    x=e[:]
    while x and not x[-1]: x.pop()
    print(h, 'IGUAL ao esperado' if b==x else 'DIFERENTE '+str([(i,p,q) for i,(p,q) in enumerate(zip(b,x)) if p!=q][:3])+f' {len(b)}/{len(x)}')
