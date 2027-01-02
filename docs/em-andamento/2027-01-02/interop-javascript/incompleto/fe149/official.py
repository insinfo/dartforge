"""official.py VERSION: `dart analyze` over the cells in groups; a group that makes the server fail is split until the cell is alone. off.VERSION.tsv: cell, file, code, severity, offset, end, message, correction, documentation"""
import json,os,re,subprocess,sys
V=sys.argv[1]; H='target/tmp-macrust/h7/fe149/'; os.chdir(H)
D='$DISK/tools/dart/%s/dart-sdk/bin/dart'%V; out=open('off.%s.tsv'%V,'w'); bad=[]
def run(cells):
    r=subprocess.run([D,'analyze','--format=json',*['w/'+c for c in cells]],capture_output=True,text=True)
    m=re.search(r'^\{"version".*$',r.stdout,re.M)
    if 'unexpected error' in r.stderr+r.stdout or not m:
        if len(cells)==1: bad.append(cells[0]); out.write('%s\tFAILS\t%s\n'%(cells[0],(r.stderr+r.stdout).replace('\n',' / ')[:600])); return
        h=len(cells)//2; run(cells[:h]); run(cells[h:]); return
    for d in json.loads(m[0])['diagnostics']:
        p=d['location']['file'].split('/fe149/w/')[1]; c,f=p.split('/',1); s=d['location']['range']
        out.write('\t'.join([c,f,d['code'],d['severity'],str(s['start']['offset']),str(s['end']['offset']),json.dumps(d['problemMessage'].replace(H,'')),json.dumps((d.get('correctionMessage') or '').replace(H,'')),str('documentation' in d),json.dumps([(x['location']['file'].split('/w/')[1],x['location']['range']['start']['offset'],x['message']) for x in d.get('contextMessages',[])])])+'\n')
    out.flush()
L=sorted(os.listdir('w'))
for i in range(0,len(L),24): run(L[i:i+24])
print(V,len(L),'cells;',len(bad),'make it fail:',bad)
