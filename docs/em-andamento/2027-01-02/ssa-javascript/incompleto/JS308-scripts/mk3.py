import re
u=open('o2-u.js',encoding='utf-8').read()
def fn(t,n,body):
    i=t.index('function S$%s($this, other) {'%n); j=t.index('\n}\n',i)
    return t[:i]+t[i:j+3].replace('S$%s('%n,'S$%sSlow('%n)+'function S$%s($this, other) {\n  return %s;\n}\n'%(n,body)+t[j+3:]
x=fn(u,'leftShift','(other & 31) === other ? ($this << other) >>> 0 : S$leftShiftSlow($this, other)')
x=fn(x,'rightShift','(other & 31) === other ? $this > 0 ? $this >>> other : ($this >> other) >>> 0 : S$rightShiftSlow($this, other)')
open('o2-x.js','w',encoding='utf-8').write(x)
i=x.index('function S$compareTo($this, b) {'); j=x.index('\n}\n',i)
b=x[i:j+3]
k=b.index('      if ($this === b) {')
slow='function S$compareSlow($this, b) {\n'+b[k:-3].rsplit('    }\n  }',1)[0]+'}\n'
x=x[:i]+slow+'function S$compareTo($this, b) {\n  return $this < b ? -1 : $this > b ? 1 : S$compareSlow($this, b);\n}\n'+x[j+3:]
open('o2-x.js','w',encoding='utf-8').write(x)
