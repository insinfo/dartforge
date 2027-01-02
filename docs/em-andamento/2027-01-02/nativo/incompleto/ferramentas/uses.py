"""uses.py TREE DIFF…: every capitalised name on a + line of a .rs file must be imported, defined or already used as a bare name in that file (TREE has the diff applied)."""
import re,sys,os
tree=sys.argv[1]; bad=0; seen=0
for d in sys.argv[2:]:
    f=None; added={}
    for l in open(d):
        if l.startswith('+++ b/'): f=l[6:].strip()
        elif l.startswith('+') and f and f.endswith('.rs'):
            t=re.sub(r'"(\\.|[^"\\])*"','""',l[1:]); t=re.sub(r'//.*','',t)
            for m in re.finditer(r"(?<![\w:.'])([A-Z]\w*)\b",t): added.setdefault(f,set()).add(m.group(1))
    for f,names in added.items():
        raw=open(os.path.join(tree,f)).read(); s=re.sub(r'//.*','',raw)
        uses=' '.join(re.findall(r'\buse\s[^;]+;',s)); globs='*' in uses
        for n in sorted(names):
            seen+=1
            if n in ('Self','Some','None','Ok','Err','Option','Result','Vec','String','Box','Default','Clone','Iterator','Fn','FnMut','FnOnce','From','Into','Drop','Copy','ToString','IntoIterator','Send','Sync','PartialEq','Eq'): continue
            if re.search(r'\b'+n+r'\b',uses): continue
            if re.search(r'\b(struct|enum|trait|type|const|static|union|macro_rules!)\s+(mut\s+)?'+n+r'\b',s): continue
            if re.search(r'^\s*'+n+r'\s*(\(|\{|,|=)',s,re.M) and re.search(r'\benum\b',s): continue
            if re.search(r'<[^<>()]*\b'+n+r'\b[^<>()]*>\s*\(',s) : continue
            bad+=1; print('NOT IMPORTED' if not globs else 'CHECK (glob use)',f,n)
print(f'{seen} names, {bad} to look at')
