import re
s=open('w_mine_abD.js').read()
a=re.findall(r'!\(t\$T\d+\?\?t\$R\(`@\(\|a,\|A\)`\)\)\[_is\]\(onError\)',s); print(len(a))
sig=s.replace(a[0],'typeof onError!="function"'); open('w_mine_sig.js','w').write(sig)
i=s.index('L$aw$$Mine='); print(s[i:i+500])
