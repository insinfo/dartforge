"""edit.py TREE ID prod LIB | dev dart_sdk.js: applies to the files the edits that the comment `ID` starts in the sources of TREE."""
import re,sys,json
tree,ids,kind,dest=sys.argv[1:5]
L=re.compile(r'r#"(.*?)"#|"((?:[^"\\]|\\.)*)"',re.S)
def lits(t): return [a if b=='' and a else (json.loads('"'+b+'"') if b else '') for a,b in L.findall(t)]
for ID in ids.split(','):
    if kind=='prod':
        s=open(tree+'/crates/emit_js/src/sdk_patches.rs').read(); i=s.index('(%s).\n    ('%ID); e=s.index('\n    //',i); v=lits(s[i:e]); n=3
    else:
        s=open(tree+'/crates/emit_js/src/lib.rs').read(); i=s.index('        // %s (see `sdk_patches`)'%ID); i=s.index('\n',i); e=min(x for x in (s.find('\n        // ',i),s.find('"dart.constants = new Map();\\n"',i)) if x>0); v=lits(s[i:e]); n=2
    assert len(v)%n==0,(ID,len(v)); c=0
    for k in range(0,len(v),n):
        f=dest+'/'+v[k] if n==3 else dest; a,b=v[k+n-2],v[k+n-1]; t=open(f).read(); assert t.count(a)==1,(ID,f,t.count(a),a[:80]); open(f,'w').write(t.replace(a,b)); c+=1
    print(ID,kind,c,'edits')
