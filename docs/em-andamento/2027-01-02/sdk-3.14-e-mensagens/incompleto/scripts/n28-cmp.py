import glob,os
for f in sorted(glob.glob('p/*.dart')):
    n=os.path.basename(f)[:-5]; a=open(f'k/{n}.v').readline().strip(); b=open(f'o/{n}.v').readline().strip()
    if a!=b: print(n,'CFE',a,'ours',b, [l for l in open(f'o/{n}.txt').read().splitlines() if 'rror' in l][:1])
