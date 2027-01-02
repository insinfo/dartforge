"""The merged integers.dart of Dart 3.14, by replacing only the text of `gcd` in the merged file of before N428.
Checks: with the `gcd` of N428 the hash is the one of the list; then the same with the new `gcd`.  merge.py OUT_old OUT_new"""
import subprocess,sys,os,re
L={}; exec(open('../tmp-tools/b3lib.py').read(),L); h=L['h']
g=lambda a: subprocess.run(['git','show',a],capture_output=True,check=True).stdout.decode()
def gcd(t):
    i=t.index('  int gcd(int other) {\n'); return t[i:t.index('\n  }\n',i)+5]
m=open('dfcache/sdk-overlay/74dd3de2ff95ad89/_internal/vm/lib/integers.dart').read()
o=gcd(m); print('times:',m.count(o))
for k in ('old','new'):
    t=m.replace(o,gcd(open(f'out/g314/{k}/native_sdk/core/integers.dart').read()))
    p=f'out/g314/c{k}/sdk-overlay/x/_internal/vm/lib/integers.dart'; os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'w').write(t); print(k,h(t.encode()))
