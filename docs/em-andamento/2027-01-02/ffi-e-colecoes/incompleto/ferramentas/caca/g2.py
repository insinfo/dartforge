# H11: interop: each way to declare a member by each type, read, written and called, static and dynamic
types={'int':('1','7'),'double':('1.5','2.5'),'num':('1','2.5'),'String':("'s'","'z'"),'bool':('true','false'),'JSNumber':('1.toJS','2.toJS'),'JSString':("'s'.toJS","'z'.toJS"),'JSObject':('JSObject()','JSObject()'),'JSArray':('[1.toJS].toJS','<JSNumber>[].toJS'),'JSAny':('1.toJS',"'k'.toJS")}
decl=[];use=[]
for t,(a,b) in types.items():
    for q in ['','?']:
        n=t+('N' if q else '')
        decl.append(f"extension type O{n}._(JSObject _) implements JSObject {{ external O{n}({{{t}{q} f, {t}{q} g}}); external {t}{q} f; external {t}{q} get g; external set g({t}{q} v); @JS('f') external {t}{q} r; @JS('m') external {t}{q} m({t}{q} v); @JS('m') external {t}{q} o([{t}{q} v]); external {t}{q} operator [](int i); external void operator []=(int i, {t}{q} v); external static {t}{q} s; }}")
        decl.append(f"extension X{n} on O{n} {{ @JS('f') external {t}{q} x; @JS('m') external {t}{q} xm({t}{q} v); {t}{q} get y => f; }}")
        decl.append(f"@JS('top') external {t}{q} top{n}; @JS('id') external {t}{q} id{n}({t}{q} v); @JS('O') extension type S{n}._(JSObject _) {{ external static {t}{q} s; external static {t}{q} id({t}{q} v); }}")
        v=[('v',a),('w',b)]+([('n','null')] if q else [])
        for k,e in v:
            use.append(f"""  {{ final {t}{q} a = {e}; final o = O{n}(f: a, g: a); final p = '{n} {k}';
    t('$p f', () => o.f); t('$p g', () => o.g); t('$p r', () => o.r); t('$p x', () => o.x); t('$p y', () => o.y);
    o.f = a; t('$p f=', () => o.r); o.r = a; t('$p r=', () => o.f); o.x = a; t('$p x=', () => o.f); t('$p =', () => o.g = a);
    method(o); t('$p m', () => o.m(a)); t('$p o', () => o.o(a)); t('$p xm', () => o.xm(a)); t('$p o0', () => o.o());
    o[3] = a; t('$p []', () => o[3]); t('$p [] none', () => o[4]);
    top{n} = a; t('$p top', () => top{n}); t('$p id', () => id{n}(a)); S{n}.s = a; t('$p static', () => S{n}.s); t('$p staticid', () => S{n}.id(a));
    final missing = O{n}(); t('$p missing', () => missing.f); t('$p missing is', () => missing.f == null);
    t('$p other', () {{ set(o, 'f', 'text'.toJS); return o.f; }}); t('$p other n', () {{ set(o, 'f', 3.5.toJS); return o.f; }}); t('$p other null', () {{ set(o, 'f', null); return o.f; }});
  }}""")
p="""import 'dart:js_interop';
import 'dart:js_interop_unsafe';
@JS() external void method(JSObject o);
@JS('set') external void set(JSObject o, String n, JSAny? v);
String show(Object? v) { if (v is int) return 'int $v'; if (v is double) return 'double $v'; if (v is String) return 'String $v'; if (v is bool) return 'bool $v'; if (v == null) return 'null'; if (v is List) return 'List ${v.length}'; return 'object'; }
void t(String n, Object? Function() f) { String r; try { r = show(f()); } catch (e) { r = e is TypeError ? 'TypeError' : e is NoSuchMethodError ? 'NSM' : 'error'; } print('$n: $r'); }
"""+'\n'.join(decl)+"\nvoid main() {\n"+'\n'.join(use)+"\n}\n"
open('t/H11.dart','w').write(p)
open('t/H11.cjs','w').write("globalThis.method = o => { o.m = function(v) { return v; }; };\nglobalThis.set = (o, n, v) => { o[n] = v; };\nglobalThis.id = v => v;\nglobalThis.O = {id: v => v};\n")
