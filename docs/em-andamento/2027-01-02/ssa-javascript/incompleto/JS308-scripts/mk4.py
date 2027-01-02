import re
x=open('o2-x.js',encoding='utf-8').read()
def rep(a,b):
    global x
    assert x.count(a)==1,(x.count(a),a); x=x.replace(a,b)
rep('return $this < b ? -1 : $this > b ? 1 : S$compareSlow($this, b);','if ($this < b) return -1;\n  if ($this > b) return 1;\n  if ($this === b && !($this === 0)) return 0;\n  return S$compareSlow($this, b);')
rep('if (S$P__interceptors__isInt32($this, $this) && S$P__interceptors__isInt32($this, other) && !(0 === other) && !(-1 === other)) {','if (($this | 0) === $this && (other >= 1 || other < -1)) {')
i=x.index('function S$floor($this) {'); j=x.index('\n}\n',i); old=x[i:j+3]
x=x[:i]+'''function S$floor($this) {
  if ($this >= 0) {
    if ($this <= 2147483647) return $this | 0;
  } else if ($this >= -2147483648) {
    let truncated = $this | 0;
    return $this === truncated ? truncated : truncated - 1;
  }
'''+old[old.index('\n')+1:]+x[j+3:]
open('o2-y.js','w',encoding='utf-8').write(x)
