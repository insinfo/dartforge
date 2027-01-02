"""union.py FILE…: keeps both sides of each conflict, ours first (rows that two specifications append)."""
import sys,re
for p in sys.argv[1:]:
    s=open(p).read()
    s,n=re.subn(r'<<<<<<< [^\n]*\n(.*?)(?:\|\|\|\|\|\|\| [^\n]*\n.*?)?=======\n(.*?)>>>>>>> [^\n]*\n',lambda m:m[1]+m[2],s,flags=re.S)
    assert '<<<<<<<' not in s; open(p,'w').write(s); print(p,n)
