"""Applies the approved diffs in order on a temporary index and says which ones do not apply.
usage: seq.py LIST [BASE]   LIST: lines 'ID path', # comments"""
import subprocess,sys,os,hashlib,tempfile
# A copy of tmp-tools/land/seq.py with an empty work tree of its own: `git apply --cached
# --3way` writes the files that the index has and the work tree does not.
R='/Volumes/ssd_dock/MyRustProjects/dartforge'; os.chdir(R)
env=dict(os.environ,GIT_INDEX_FILE=R+'/target/tmp-hunt/tmp/seq.%d.index'%os.getpid(),GIT_DIR=R+'/.git',GIT_WORK_TREE=tempfile.mkdtemp(dir=R+'/target/tmp-hunt/tmp',prefix='seqtree'))
# In the work tree: from another directory, git writes the files there.
def g(*a,**k): return subprocess.run(['git',*a],env=env,cwd=env['GIT_WORK_TREE'],capture_output=True,text=True,**k)
base=sys.argv[2] if len(sys.argv)>2 else 'eb8cf7fec'
try: os.unlink(env['GIT_INDEX_FILE'])
except OSError: pass
assert g('read-tree',base).returncode==0
ok=bad=0
for l in open(sys.argv[1]):
    l=l.split('#')[0].split()
    if not l: continue
    i,p=l[0],R+'/target/'+l[1]
    if not os.path.exists(p): print('NOFILE',i,p); bad+=1; continue
    h=hashlib.sha256(open(p,'rb').read()).hexdigest()[:12]
    how='ok'
    r=g('apply','--cached',p)
    if r.returncode:
        # everything except the two documents that are joined by hand
        x=g('apply','--cached','--exclude=docs/PENDENCIAS.md','--exclude=docs/BUGS-DART-UPSTREAM.md','--exclude=crates/differential/production_levels.tsv',p)
        how='ok-without-docs' if x.returncode==0 else 'FAIL'
        if how=='FAIL':
            t=g('write-tree').stdout.strip()
            y=g('apply','--cached','--3way','--exclude=docs/PENDENCIAS.md','--exclude=docs/BUGS-DART-UPSTREAM.md','--exclude=crates/differential/production_levels.tsv',p)
            u=sorted({a.split('\t')[1] for a in g('ls-files','-u').stdout.splitlines()})
            if y.returncode==0 and not u: how='3WAY'
            else:
                r.stderr=y.stderr+'\nUNMERGED '+' '.join(u)
                g('read-tree',t)
    if how=='FAIL':
        bad+=1; print('FAIL',i,h,p); print('   '+'\n   '.join(r.stderr.strip().splitlines()[-14:]))
    else:
        ok+=1; print(how,i,h,g('write-tree').stdout[:12])
print(ok,'applied',bad,'not')
os.unlink(env['GIT_INDEX_FILE'])
import shutil
left=[x for _,_,f in os.walk(env['GIT_WORK_TREE']) for x in f]
if left: print('3way wrote',left)
shutil.rmtree(env['GIT_WORK_TREE'])
