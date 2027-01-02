"""row.py ID: inserts main/rows/ID in docs/PENDENCIAS.md of the work copy, after the last row of its series (main/rows/.last-FE, .last-N)."""
import sys
F='target/tmp-native/fichas/main/rows/'; P='target/tmp-native/spec/docs/PENDENCIAS.md'
i=sys.argv[1]; row=open(F+i).read().strip('\n'); kind='FE' if i.startswith('FE') else 'N'
order={'FE':['FE94','FE101','FE96','FE97','FE90','FE127','FE117'],'N':['N296','N288','N291','N278','N292','N202','N286','N297','N298','N326','N325']}[kind]
L=open(P).read().split('\n')
assert not any(l.startswith(f'| {i} ') or l.startswith(f'| {i},') for l in L), 'there already'
for p in reversed(order[:order.index(i)]):
    at=[n for n,l in enumerate(L) if l.startswith(f'| {p} ') or l.startswith(f'| {p},')]
    if at: break
assert len(at)==1,at; L.insert(at[0]+1,row); open(P,'w').write('\n'.join(L)); print(i,'after',p)
