import re, json, collections, statistics as S
N = collections.defaultdict(list)
def add(where, page, line):
    n, o, t = page.rsplit('.', 2); m = re.match(r'(\w+)\(RunTime\): ([\d.]+)', line)
    if m: N[(where, o, n.replace('h.', 'by hand: ') + (' (create)' if m[1] == 'create' else ''), t)].append(float(m[2]))
for l in open('solo.txt'):
    b, _, r = l.partition(' '); 
    if b.count('.') >= 2: add('node', b, r)
for l in open('chrome.jsonl'):
    r = json.loads(l)
    for k, v in r['scores'].items(): add('Chrome', r['name'], f'{k}(RunTime): {v}')
for k in sorted({x[:3] for x in N}): print('| ' + ' | '.join(k) + ' | ' + ' | '.join('%.2f' % S.median(N[k + (t,)]) if N[k + (t,)] else '-' for t in ('0', '1', '2', '3', '4', '8', '32')) + ' |')
