"""ficha.py: fichas/JS400.md and fichas/JS234.md; run.{lazy,choice}.md has the results, disc.{lazy,choice}.md the answers to the review"""
R='target/'; J=R+'tmp-macrust/h7/j234/'
base=open(R+'tmp-tools/land/TIP').read().strip()[:9]; arg=open(R+'tmp-macrust/msg/js234-argumento.txt').read().split('\n',1)[1].strip()
for part,name in (('lazy','js400'),('choice','js234')):
    t=open(J+part+'.md').read()
    for k,f in (('RUN','run'),('DISC','disc')): t=t.replace('@'+k+'@',open(J+f+'.'+part+'.md').read().strip())
    t=t.replace('@BASE@',base).replace('@ARG@',arg)
    open(R+'tmp-macrust/fichas/'+name.upper()+'.md','w').write(t+'```diff\n'+open(J+name+'.diff').read()+'```\n')
