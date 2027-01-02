"""The merged isolate_patch.dart of Dart 3.14 by hand: each declaration named in `take` is the text of our reviewed
isolate_patch.dart, and the rest is the text of Dart 3.14.5. Compares a merged file, made before N272, after N272's change."""
import subprocess,sys,json
L={}; exec(open('../tmp-tools/b3lib.py').read(),L); h=L['h']
g=lambda a: subprocess.run(['git','show',a],capture_output=True,check=True).stdout.decode()
T='ddecb0444'; P='native_sdk/isolate/isolate_patch.dart'
print(subprocess.run(['git','log','--oneline','-6',T,'--',P,'native_sdk/3.14'],capture_output=True,text=True).stdout)
d=subprocess.run(['git','diff','f8d99c794~',T,'--',P],capture_output=True,text=True).stdout; print(d)
import glob
for p in glob.glob('dfcache/sdk-overlay/*/_internal/vm/lib/isolate_patch.dart'):
    t=open(p).read(); print(h(t.encode())[:10],p,len(t))
import os,tempfile
d=os.getcwd()+'/out/g314/iso'; os.makedirs(d,exist_ok=True)
SDK=open('/Volumes/ssd_dock/tools/dart/3.14.5/dart-sdk/lib/_internal/vm/lib/isolate_patch.dart').read()
for to in ('f8d99c794~','f8d99c794',T):
    for c in 'c252e80fc f6331fe02 5402e21e9 9144c59f5 e239022d0'.split():
        p=subprocess.run(['git','diff',c,to,'--',P],capture_output=True).stdout
        for m in glob.glob('dfcache/sdk-overlay/*/_internal/vm/lib/isolate_patch.dart'):
            f=d+'/m.dart'; open(f,'w').write(open(m).read()); open(d+'/p','wb').write(p)
            r=subprocess.run(['/usr/bin/patch','-s','-f','-r','/dev/null',f,d+'/p'],capture_output=True) if p else None
            x=h(open(f,'rb').read())
            if x[:8] in ('942a632d','c165bf69'): print(to,c,m.split('/')[2],x[:12]); open(d+'/'+x[:8]+'.dart','w').write(open(f).read())
