# H01, H02: each kind of member over each other kind, every relation and access, without external
K={'F':'int a = 10;','G':"int get a { log('get'); return 20; } set a(int v) { log('set $v'); }",
'L':"late int a = init('late', 30);",'U':'late int a;','C':'covariant num a = 40;','N':'covariant num? a = 50;','D':'covariant dynamic a = 60;','W':"abstract int a;"}
def body(tag,k): return K[k].replace("'get'",f"'{tag}.get'").replace("'set $v'",f"'{tag}.set $v'").replace("'late'",f"'{tag}.late'")
ty=lambda k:{'C':'num','N':'num?','D':'dynamic'}.get(k,'int')
num=lambda k:{'N':'(%s)!','D':'(%s as num)'}.get(k,'%s')
def sup(k): r=num(k)%'super.a'; return f"Object? sr() => super.a; void sw() {{ super.a = 5; }} void sc() {{ super.a = ({r}).toInt() + 6; }}"
def ok(b,o): return o in {'C':'FGLUC','N':'FGLUCN','D':'FGLUCND'}.get(b,'FGLUW')
import sys
def gen(name,bases,overs):
    c=[];m=[]
    for b in bases:
        ab='abstract ' if b=='W' else ''
        r=num(b)%'a'; ins=f"Object? ir() => a; void iw() {{ a = 1; }} void ic() {{ a = ({r}).toInt() + 2; }} Object? iq() {{ final f = () => a; a = 6; return f(); }} Object? il() {{ var s = 0; for (var i = 0; i < 3; i++) {{ s += ({r}).toInt(); a = i; }} return s; }}"
        c.append(f"{ab}class B{b} {{ {body('B'+b,b)} {ins} }}")
        ro=num(b)%'o.a'
        c.append(f"void via{b}(String n, B{b} o) {{ t('$n r', () => o.a); t('$n w', () => o.a = 1); t('$n c', () => o.a = ({ro}).toInt() + 2); "+("t('$n i', () => o.a++); t('$n ca', () => o.a += 3); " if b!='N' else "t('$n q', () => o.a ??= 4); ")+f"t('$n p', () {{ final B{b}(:a) = o; return a; }}); t('$n cs', () => (o..a = 8..a = 9).a); inside(n, o); }}")
        if b!='W': m.append(f"  via{b}('B{b}', B{b}()); all('B{b}', B{b}());")
        for o in overs:
            if not ok(b,o): continue
            n=b+o; bd=body('S'+n,o)
            if o=='W': 
                if b=='W': continue
            s='' if b=='W' else sup(b)
            c.append(f"class S{n} extends B{b} {{ {bd} {s} }}")
            c.append(f"mixin M{n} on B{b} {{ {bd} {s} }} class A{n} extends B{b} with M{n} {{}}".replace(f" {s} }} class",f" {s} }} class") if b!='W' else f"mixin M{n} on B{b} {{ {bd} }} class A{n} extends SWF with M{n} {{}}")
            c.append(f"class T{n} extends S{n} {{ {sup(o if o!='W' else b)} }}")
            c.append(f"class V{n} extends S{n} {{ noSuchMethod(i) => 77; }}")
            for p in 'SATV':
                m.append(f"  via{b}('{p}{n}', {p}{n}()); all('{p}{n}', {p}{n}());"+(f" sup('{p}{n}', {p}{n}());" if not (b=='W' and p!='T') else ''))
        c.append(f"class Z{b} implements B{b} {{ noSuchMethod(i) => i.isSetter ? log('nsm ${{i.positionalArguments}}') : 88; }}")
        m.append(f"  via{b}('Z{b}', Z{b}()); all('Z{b}', Z{b}());")
    p="""final out = <String>[];
void log(String s) => out.add(s);
int init(String s, int v) { log(s); return v; }
void t(String n, Object? Function() f) { out.clear(); String r; try { r = '${f()}'; } catch (e) { r = e is NoSuchMethodError ? 'NSM' : e is TypeError ? 'TypeError' : e is Error && '$e'.contains('LateInit') ? 'late' : 'error'; } print('$n: ${out.join(', ')} $r'); }
void inside(String n, dynamic o) { t('$n ir', () => o.ir()); t('$n iw', () { o.iw(); return 0; }); t('$n ic', () { o.ic(); return 0; }); t('$n iq', () => o.iq()); t('$n il', () => o.il()); }
void all(String n, dynamic o) { t('$n dr', () => o.a); t('$n dw', () => o.a = 3); t('$n dc', () => o.a += 4); t('$n dx', () => o.a = 'x'); t('$n dr2', () => o.a); }
void sup(String n, dynamic o) { t('$n sr', () => o.sr()); t('$n sw', () { o.sw(); return 0; }); t('$n sc', () { o.sc(); return 0; }); }
"""+'\n'.join(c)+"\nvoid main() {\n"+'\n'.join(m)+"\n}\n"
    open('t/'+name+'.dart','w').write(p)
gen('H01','FGLU','FGLU'); gen('H02','CND','FGLUCND'); gen('H03','FW','FGLU')
