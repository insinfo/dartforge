import re,sys
for k in ('value','mine','own','ready'):
    for src,tag in (('r_%s.js'%k,'c'),('w_%s_abd.js'%k,'abcd')):
        s=open(src).read()
        # the end of the SDK: the variables of the recipes
        m=re.search(r'(var |,)t\$T0=',s); assert m,src
        s=re.sub(r'dart\$\$defineLazy\(async,\{get c\(\)\{return dart\$\$const\(new async\$\$_RootZone\.a\)\}\}\)','void 0',s)
        s=s.replace('dart$$defineLazy(async,{get o(){return async.c},set o(value){}})','void 0')
        s=re.sub(r'\basync\.o\b','Z$cur',s); s=re.sub(r'\basync\.c\b','Z$root',s)
        m=re.search(r'(var |,)t\$T0=',s); ini='Z$root=dart$$const(new async$$_RootZone.a),Z$cur=Z$root'
        s=s[:m.start()]+(','+ini if m[1]==',' else 'var '+ini+';')+s[m.start():]
        s=s.replace('(function(){','(function(){var Z$root,Z$cur;',1)
        open('w_%s_%s.js'%(k,tag),'w').write(s); print(k,tag,m[1],s.count('Z$cur'))
