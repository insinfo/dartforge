"""One program for each cell (what makes the parameter covariant) x (the member): each has all the callers."""
import os,sys
D=os.path.dirname(os.path.abspath(__file__))+'/p/'
# A member: declaration(type, word, what it answers), and its uses.
def member(k,ty,word,who):
    """The declaration; `who` None: without a body."""
    w='covariant ' if word else ''
    t=ty.rstrip('?') if ty=='Object?' else ty
    opt='Object?' if ty=='Object?' else ty.rstrip('?')+'?'
    b=lambda ps,ret='String',name='m':(f'{ret} {name}({ps})'+(f" => '{who} $x';" if who else ';'))
    return {
     'req':b(f'{w}{ty} x'),
     'opt':b(f'[{w}{opt} x'+(f' = {5 if ty[0]!="T" else None}]'.replace('None','null') if who else ']')),
     'named':b('{'+f'{w}{opt} x'+(' = 5' if who and ty[0]!='T' else '')+'}'),
     'gen':b(f'{w}{ty} x',name='m<S>').replace('$x','$x $S'),
     'two':b(f'int a, {w}{ty} x').replace('$x','$a $x'),
     'op':b(f'{w}{ty} x',name='operator +'),
     'set':(f"set m({w}{ty} x)"+(f" {{ print('{who} $x'); }}" if who else ';')),
     'index':(f"void operator []=(int i, {w}{ty} x)"+(f" {{ print('{who} $i $x'); }}" if who else ';')),
    }[k]
FIELD={'field'}
USE={'req':'{o}.m({x})','opt':'{o}.m({x})','named':'{o}.m(x: {x})','gen':'{o}.m<bool>({x})','two':'{o}.m(1, {x})','op':'{o} + {x}','set':'{o}.m = {x}','index':'{o}[1] = {x}','field':'{o}.m = {x}'}
SHAPE={'req':('','{t}'),'opt':('','[{t}]'),'named':('','{{{t} x}}'),'gen':('<S>','{t}'),'two':('','int, {t}')}
# What makes it covariant: the classes, the static type of the view, and the class made.
def source(s,k):
    m=lambda ty,word=False,who=None:member(k,ty,word,who)
    t='int' if k not in('opt','named') else 'int?'
    O='Object?'
    nsm="  @override\n  dynamic noSuchMethod(Invocation i) { final r = 'nsm ${i.typeArguments} ${i.positionalArguments} ${i.namedArguments.length}'; if (i.isSetter || i.memberName == #[]=) print(r); return r; }"
    c={
     'none':[f"class C {{\n  {m(t,False,'C')}\n}}"],
     'word':[f"abstract class V {{\n  {m(O)}\n}}",f"class C implements V {{\n  @override\n  {m(t,True,'C')}\n}}"],
     'inherited':[f"class V {{\n  {m(O,True,'V')}\n}}",f"class C extends V {{\n  @override\n  {m(t,False,'C')}\n}}"],
     'interface':[f"abstract class V {{\n  {m(O,True)}\n}}",f"class C implements V {{\n  @override\n  {m(t,False,'C')}\n}}"],
     'subclass':[f"abstract class V {{\n  {m(O,True)}\n}}",f"class B {{\n  {m(t,False,'B')}\n}}","class C extends B implements V {}"],
     'mixin':[f"abstract class V {{\n  {m(O,True)}\n}}",f"mixin M {{\n  {m(t,False,'M')}\n}}","class C extends V with M {}"],
     'class':[f"class V<T> {{\n  {m('T' if t=='int' else 'T?',False,'V')}\n}}","class C extends V<int> {}"],
     'classwide':[f"class B {{\n  {m(t,False,'B')}\n}}",f"abstract class V<T> {{\n  {m('T' if t=='int' else 'T?')}\n}}","class C extends B implements V<int> {}"],
     'nsm':[f"abstract class V {{\n  {m(O,True)}\n}}",f"class C implements V {{\n  @override\n  {m(t,False)}\n{nsm}\n}}"],
     'nsmclass':[f"abstract class V<T> {{\n  {m('T' if t=='int' else 'T?')}\n}}",f"class C implements V<int> {{\n{nsm}\n}}"],
    }[s]
    view={'none':None,'class':'V<Object?>','classwide':'V<Object?>','nsmclass':'V<Object?>'}.get(s,'V')
    return c,view
def program(s,k,open_):
    cs,view=source(s,k); u=USE[k]; out=[f"// What makes the parameter covariant: {s}. The member: {k}."+(" Another class has its own." if open_ else '')+"\n"]
    out+=[c+'\n' for c in cs]
    if view:
        on='V<Object?>' if '<' in view else 'V'
        if s in('class','classwide','nsmclass'):
            out.append(f"mixin U<T> on V<T> {{\n  Object? up(T x) => {'0;' if 0 else ''}{{}};\n}}\n") if 0 else None
            ty='T'; head='mixin U<T> on V<T>'; app='class CU = C with U<int>;'
        else: ty='Object?'; head='mixin U on V'; app='class CU = C with U;'
        sup=u.format(o='super',x='x'); 
        out.append(f"{head} {{\n  Object? up({ty} x) "+(f"{{\n    {sup};\n    return null;\n  }}" if k in('set','index') else f"=> {sup};")+(f"\n  Object? get torn => super.m;\n  bool get same => super.m == m;" if k in SHAPE else '')+"\n}\n"); out.append(app+'\n')
    if open_:
        sub={'none':'int'}.get(s,'int'); t='int' if k not in('opt','named') else 'int?'
        wide = s in('none','word','inherited','interface','subclass','mixin','nsm')
        out.append(f"class Other extends C {{\n  @override\n  {member(k,'Object?' if wide else t,False,'Other')}\n}}\n")
    out.append("""void show(String label, Object? Function() body) {
  try {
    print('$label: ${body()}');
  } on TypeError {
    print('$label: TypeError');
  } on NoSuchMethodError {
    print('$label: NoSuchMethodError');
  }
}
""")
    b=[]
    stmt=k in('set','index')
    call=lambda o,x:(f"{{ {u.format(o=o,x=x)}; return 'done'; }}" if stmt else f"=> {u.format(o=o,x=x)};").rstrip(';')
    vals=['1',"'x'",'null']
    a="void uses(String who, "+(view or 'C')+" v) {\n  final dynamic d = v;\n"
    for x in vals:
        if view: a+=f"  show('$who view {x.replace(chr(39),'')}', () {call('v',x)});\n"
        a+=f"  show('$who dynamic {x.replace(chr(39),'')}', () {call('d',x)});\n"
    if k=='opt': a+="  show('$who view none', () => v.m());\n  show('$who dynamic none', () => d.m());\n"
    if k=='named': a+="  show('$who view none', () => v.m());\n  show('$who dynamic none', () => d.m());\n"
    if k=='gen': a+="  show('$who view inferred', () => v.m(1));\n  show('$who dynamic inferred', () => d.m(1));\n"
    if k in SHAPE:
        # the shape of a call of the detached function
        fx=u.replace('{o}.m','{o}')
        a+="  final f = v.m;\n  final dynamic g = f;\n"
        for x in vals:
            if view: a+=f"  show('$who torn {x.replace(chr(39),'')}', () => {fx.format(o='f',x=x)});\n"
            a+=f"  show('$who torn dynamic {x.replace(chr(39),'')}', () => {fx.format(o='g',x=x)});\n"
            ap={'req':f'[{x}]','opt':f'[{x}]','named':f'[], {{#x: {x}}}','gen':f'[{x}]','two':f'[1, {x}]'}[k]
            a+=f"  show('$who apply {x.replace(chr(39),'')}', () => Function.apply(f, {ap}));\n"
        a+="  show('$who too many', () => g(1, 2, 3, 4));\n  show('$who dynamic too many', () => d.m(1, 2, 3, 4));\n  show('$who type arguments', () => g<int, int>(1));\n"
        tp,sh=SHAPE[k]
        ts=['int','Object?','String','int?']
        a+="  print('$who type ${["+', '.join(f"f is String Function{tp}({sh.format(t=t)})" for t in ts)+"]}');\n  print('$who same ${f == v.m}');\n"
    a+="}\n"; out.append(a)
    b.append("void main() {"); b.append("  uses('C', C());")
    if open_: b.append("  uses('Other', Other());")
    if view:
        arg='U<Object?>' if s in('class','classwide','nsmclass') else 'U'
        b.append(f"  final {arg} up = CU();")
        for x in vals: b.append(f"  show('super {x.replace(chr(39),'')}', () => up.up({x}));")
        if k in SHAPE:
            fx=u.replace('{o}.m','{o}')
            b.append("  final dynamic torn = up.torn;")
            for x in vals: b.append(f"  show('super torn {x.replace(chr(39),'')}', () => {fx.format(o='torn',x=x)});")
            tp,sh=SHAPE[k]
            b.append("  print('super type ${["+', '.join(f"torn is String Function{tp}({sh.format(t=t)})" for t in ['int','Object?','String','int?'])+"]}');")
            b.append("  print('super same ${up.same}');")
    b.append("}\n"); out.append('\n'.join(b))
    return '\n'.join(out)
import re,glob
S=['none','word','inherited','interface','subclass','mixin','class','classwide','nsm','nsmclass']
K=['req','opt','named','gen','two','op','set','index']
SHOW=re.search(r'void show\(.*?\n}\n',program('none','req',0),re.S).group(0)
for f in glob.glob(D+'*.dart'): os.remove(f)
for k in K:
    for o in (0,1):
        out=[f"// The entry of a member ({k}): what makes its parameter covariant, by every caller."+(" Another class has its own." if o else '')+"\n",SHOW]; mains=[]
        for s in S:
            if s in('mixin','subclass') and k in('named','set'): continue # the front end refuses it
            t=program(s,k,o).replace(SHOW,''); t=t[t.index('\n')+2:]
            t=re.sub(r'\b(V|B|C|M|U|CU|Other)\b(?=[<( ,;{]|\()',lambda m:m.group(1)+s.capitalize(),t)
            t=t.replace('uses(','uses'+s.capitalize()+'(').replace('void main()','void '+s+'Cells()')
            out+=[f'// {s}',t]; mains.append(f"  print('== {s}');\n  {s}Cells();")
        out.append('void main() {\n'+'\n'.join(mains)+'\n}\n')
        open(D+f"{k}{'_open' if o else ''}.dart",'w').write('\n'.join(out))
print(sorted(os.listdir(D)))
