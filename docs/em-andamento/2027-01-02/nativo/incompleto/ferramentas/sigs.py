"""sigs.py OLD NEW DIFF…: functions, fields and variants whose definition differs between two trees and that the lines + of the diffs mention."""
import subprocess,sys,re,collections
def files(t): return [f for f in subprocess.run(['git','ls-tree','-r','--name-only',t,'crates'],capture_output=True,text=True).stdout.split() if f.endswith('.rs') and '/tests/' not in f]
def text(t,fs):
    p=subprocess.run(['git','cat-file','--batch'],input=''.join(f'{t}:{f}\n' for f in fs),capture_output=True,text=True,errors='replace').stdout
    return p
FN=re.compile(r'\bfn\s+(\w+)\s*(<[^(]*>)?\s*\((.*?)\)\s*(->[^{;]*)?(?=[{;]|where)',re.S)
FD=re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?(\w+):\s*([^,=;{}()]+(?:\([^)]*\))?[^,=;{}]*),\s*$',re.M)
def defs(t):
    d=collections.defaultdict(set); s=text(t,files(t)); s=re.sub(r'//[^\n]*','',s)
    for m in FN.finditer(s): d['fn '+m[1]].add(re.sub(r'\s+|,(?=\s*$)','',(m[3]+(m[4] or '')).replace('\n','')).rstrip(','))
    for m in re.finditer(r'\b(?:struct|enum)\s+(\w+)[^{;]*\{(.*?)\n\s*\}',s,re.S): d['type '+m[1]].add(re.sub(r'\s+','',m[2]))
    return d
a,b=defs(sys.argv[1]),defs(sys.argv[2]); used=set()
for p in sys.argv[3:]:
    for l in open(p,errors='replace'):
        if l[:1]=='+' : used|=set(re.findall(r'\w+',l))
for k in sorted(set(a)|set(b)):
    n=k.split()[1]
    if a[k]!=b[k] and n in used:
        print(k); [print('   old',x[:300]) for x in a[k]-b[k]]; [print('   new',x[:300]) for x in b[k]-a[k]]
