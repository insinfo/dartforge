for k in ('value','mine','own','ready'):
    s=open('w_%s_ab.js'%k).read(); a='async$$awaitWithTypeCheck=function(T,value){return T[_is](value)?'
    assert a in s; open('w_%s_abD.js'%k,'w').write(s.replace(a,a.replace('return ','return typeof value=="object"&&')))
