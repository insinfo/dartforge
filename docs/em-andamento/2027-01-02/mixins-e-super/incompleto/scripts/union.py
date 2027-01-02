import re,subprocess
for p in subprocess.run(['git','diff','--name-only','--diff-filter=U'],capture_output=True,text=True).stdout.split():
    assert p.startswith('docs/') or p.endswith('.txt'),p
    s=open(p).read()
    s=re.sub(r'(?m)^(<<<<<<< .*|=======|>>>>>>> .*)\n','',s); open(p,'w').write(s); print('union',p)
