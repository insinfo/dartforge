import json,re,collections
A=collections.Counter(); O=collections.Counter()
for l in open('an.txt'):
    p=l.split('|')
    if len(p)>6 and p[0]=='ERROR': A[(p[3].split('/')[-1][:-5],p[2].lower(),int(p[4]),int(p[5]))]+=1
for d in json.load(open('ouran.json'))['diagnostics']:
    if d['severity']=='ERROR':
        l=d['location']; s=l['range']['start']; O[(l['file'].split('/')[-1][:-5],d['code'],s['line'],s['column'])]+=1
for k in sorted((A-O)): print('FALTA',*k)
for k in sorted((O-A)): print('SOBRA',*k)
