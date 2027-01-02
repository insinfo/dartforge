"""mk.py BASE PART: PART lazy = js400.diff (a class of the browser is installed by its first object), choice = js234.diff
(which classes of the browser the program has); each one applies alone"""
import subprocess,os,sys
R='$DISK/MyRustProjects/dartforge'; J=R+'/target/tmp-macrust/h7/j234/'; S7=R+'/target/tmp-macrust/h7/s7/'
sys.path.insert(0,J); from edits import edit
env=dict(os.environ,GIT_INDEX_FILE=J+'idx'); BASE,PART=sys.argv[1:3]
def git(*a): return subprocess.run(['git','-C',R,*a],env=env,capture_output=True,check=True).stdout.decode()
def put(f,t):
    h=subprocess.run(['git','-C',R,'hash-object','-w','--stdin'],input=t.encode(),capture_output=True,check=True).stdout.decode().strip()
    git('update-index','--add','--cacheinfo','100644,%s,%s'%(h,f))
def fmt(t): return subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true'],input=t,text=True,capture_output=True,check=True).stdout
def sub(f,*ps):
    t=git('show',':'+f)
    for a,b in ps:
        assert t.count(a)==1,(f,t.count(a),a[:100]); t=t.replace(a,b)
    put(f,fmt(t))
def merged(f,ours):
    """3-way: `ours` was written over the file of j234/BASE"""
    old=git('show',open(J+'BASE').read().strip()+':'+f); new=git('show',':'+f)
    for n,t in (('a',ours),('o',old),('b',new)): open(J+'m.'+n,'w').write(t)
    r=subprocess.run(['git','merge-file','-p',J+'m.a',J+'m.o',J+'m.b'],capture_output=True,text=True); assert r.returncode==0,(f,r.returncode)
    return r.stdout
ANCHOR_LAZY='/// Interop needs the lookup even when the program has no DOM library.\n'
ANCHOR_CHOICE='/// An interface that is not a global of the page (`FontFaceSet` in Chrome 103)\n'
git('read-tree',BASE)
def done(name):
    tree=git('write-tree').strip()
    d=git('diff',BASE,tree); open(J+name,'w').write(d); print(tree); print(git('diff','--stat',BASE,tree)); sys.exit()
N='crates/emit_js_production/tests/native_classes.rs'
if PART=='choice':
    for n in ('lib','impact'):
        f='crates/world/src/%s.rs'%n; put(f,fmt(merged(f,open(J+n+'.rs').read())))
    s=open(S7+N).read(); i=s.index('/// The browser hands over objects whose class the program never names'); j=s.index('\n}\n',i)+3
    sub(N,(ANCHOR_CHOICE,s[i:j]+'\n'+ANCHOR_CHOICE))
    for n in ('apart.dart','given.dart','lists.dart','lists.cjs','unnamed.dart','unnamed.cjs','wide.dart','wide.cjs'):
        g='crates/emit_js_production/tests/programs/native_classes_'+n; put(g,open(S7+g).read())
    done('js234.diff')
assert PART=='lazy'
P='crates/emit_js/src/sdk_patches.rs'
t=git('show',':'+P); i=t.index('        r##"((classes, key, install, lists, ...more) => {'); i=t.index('((classes',i); j=t.index('  return lookup;\n})',i)
t=t[:i]+edit(t[i:j])+t[j:]
def r(a,b):
    global t
    assert t.count(a)==1,(t.count(a),a[:100]); t=t.replace(a,b)
r('''/// tag, as dart2js does (`getNativeInterceptor`). The runtime installs each
/// `@Native` class on the constructor that is a global of this page, which
/// misses a host interface without one (`DOMFileSystem`) and every object of
/// another frame. It runs only after the usual lookup finds nothing.
///
''','''/// tag, as dart2js does (`getNativeInterceptor`). In development the runtime installs
/// each `@Native` class on the constructor that is a global of this page, which
/// misses a host interface without one (`DOMFileSystem`) and every object of
/// another frame. In production (`lists`) it only records the class
/// (`registerNative`), and the first object of it installs it: reading the
/// constructor makes the browser build an interface that the program may not use.
/// The function runs only after the usual lookup finds nothing.
///
''')
WITH='''    // In production the classes of the browser come with their first object
    // (`native_class_by_tag`): a member of `Object` that is not there is asked again
    // after the class was looked for. Where the page gives values of its own choice
    // (`HOST_VALUES`), the class is asked first and nothing is read of the object.
'''
probe='''(!JS_GET_FLAG('HOST_VALUES') &&
      JS_GET_FLAG('WEB_PEERS') &&
      JS<bool>('!', '# === void 0', probe))'''
def late(sig,head,obj,member,typ=''):
    line="  var probe = JS%s('', '#[#]', %s, extensionSymbol('%s'));\n"%(typ,obj,member)
    return '''    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"%s%s"##,
        r##"%s%s  if %s {
    probe = JS%s('', '#', _withClass(%s, extensionSymbol('%s')));
  }
"##,
    ),
'''%(head,line,head,line,probe,typ,obj,member)
new=WITH+'''    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        r##"registerExtension(name, dartExtType) {
"##,
        r##"registerNative(name, type) {
  // An engine without the tags of the browser (Firefox before 78) finds no class later.
  if (JS<bool>('!', '!!#.EventTarget && !(Symbol.toStringTag in #.EventTarget.prototype)',
      global_, global_)) {
    return registerExtension(name, type);
  }
  JS('', '#.set(#, #)', _extensionMap, name, type);
}

/// What [obj] has as [member] once its native class, if it has one, is there.
_withClass(obj, member) =>
    JS('', '#(#) != null ? #[#] : void 0', _nativeClassByTag, obj, obj, member);

registerExtension(name, dartExtType) {
"##,
    ),
'''+late('','','x','_equals')+late('','','obj','hashCode')+late('',"  // If this object has a Dart toString method, call it.\n",'obj','toString')+late('','  if (obj == null) return "null";\n','obj','toString')+late('','','obj','runtimeType','<Type?>')+'''    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"toStringTearoff(obj) {
"##,
        r##"toStringTearoff(obj) {
  if (!JS_GET_FLAG('HOST_VALUES') && JS_GET_FLAG('WEB_PEERS')) {
    _withClass(obj, extensionSymbol('toString'));
  }
"##,
    ),
'''
# before the first patch of HOST_OBJECTS in the table of patches
k=t.index('        HOST_OBJECTS,\n'); k=t.rindex('    (\n',0,k)
c=k
while True:
    p=t.rindex('\n',0,c-1)+1
    if t[p:c].lstrip().startswith('//'): c=p
    else: break
print('inserted before:',t[c:c+300])
t=t[:c]+new+t[c:]
put(P,fmt(t))
sub('crates/emit_js/src/own_sdk.rs',
('''/// `Object` installs identity equality; each native *peer* is registered.
''','''/// `Object` installs identity equality; each native *peer* is registered. In
/// production a class of the browser is only recorded, and its first object installs
/// it (`sdk_patches::native_class_by_tag`).
'''),
('''        for t in tags {
            out.push_str(&format!(
                "dart.registerExtension({}, {cref});\\n",
''','''        let by_object = ctx.finds_native_classes() && ctx.is_web_library(ctx.lib_of_class(c));
        let register = if by_object {
            "registerNative"
        } else {
            "registerExtension"
        };
        for t in tags {
            out.push_str(&format!(
                "dart.{register}({}, {cref});\\n",
'''))
sub('crates/emit_js_production/src/minify.rs',('''    "registerExtension",
    "jsInteropNullCheck",
''','''    "registerExtension",
    "registerNative",
    "jsInteropNullCheck",
'''))
q='crates/emit_js_production/src/rti_rules.rs'; t=git('show',':'+q); a='for c in ["applyMixin(", "registerExtension("] {'
assert t.count(a)==2; t=t.replace(a,'for c in ["applyMixin(", "registerExtension(", "registerNative("] {'); put(q,fmt(t))
sub('crates/emit_js_production/src/unwrap.rs',('''                    | "registerExtension"
''','''                    | "registerExtension"
                    | "registerNative"
'''),('''            Some("applyMixin" | "registerExtension")''','''            Some("applyMixin" | "registerExtension" | "registerNative")'''))
T='/// A class of the browser is installed by its first object, and the constructor of one\n/// without objects is not read: reading it makes the browser build the interface.\n/// Without the tags of the objects (Firefox before 78) every class is installed at once.\n#[test]\n#[ignore = "requires Dart 3.6.2 and Node on PATH"]\nfn a_native_class_comes_with_its_first_object() {\n    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs");\n    let source = programs.join("native_classes_late.dart");\n    let prelude = programs.join("native_classes_late.cjs");\n    let directory = Scratch::new("native-classes-late");\n    let reference = directory.0.join("reference.js");\n    let output = Command::new("dart")\n        .args(["compile", "js", "-O2", "--no-source-maps"])\n        .arg(&source)\n        .arg("-o")\n        .arg(&reference)\n        .output()\n        .unwrap();\n    successful(output, "dart2js");\n    let expected = node(&prelude, &reference, "dart2js");\n    let (expected, _) = expected.split_once("constructor read").unwrap();\n    for level in ["-O1", "-O2", "-O3", "-O4"] {\n        for ssa in ["0", "1"] {\n            let artifact = directory.0.join(format!("ours{level}{ssa}.js"));\n            compile(&source, &artifact, level, ssa);\n            let what = format!("{level} ssa={ssa}");\n            let late = node(&prelude, &artifact, &what);\n            assert_eq!(late, format!("{expected}constructor read 0\\n"), "{what}");\n            let untagged = programs.join("native_classes_untagged.cjs");\n            let at_once = node(&untagged, &artifact, &what);\n            assert_eq!(at_once, format!("{expected}constructor read 1\\n"), "{what}");\n        }\n    }\n}\n\n'
sub(N,(ANCHOR_LAZY,T+ANCHOR_LAZY))
for n in ('late.dart','late.cjs','untagged.cjs'): put('crates/emit_js_production/tests/programs/native_classes_'+n,open(J+'t/native_classes_'+n).read())
# a dynamic access that asks whether the object is of JavaScript
B='crates/emit_js/src/body.rs'
sub(B,('''        let r = self.temp();
        let receiver = recv.at(P_ASSIGN);
''','''        let r = self.temp();
        let receiver = self.with_native_class(recv);
'''),('''    /// `recv` as first read, and again. A name without a property''','''    /// `recv` where the code then asks whether it is an object that no class of Dart
    /// describes: one of the browser has its class only from its first use on.
    pub(crate) fn with_native_class(&self, recv: &Js) -> String {
        let recv = recv.at(P_ASSIGN);
        if self.ctx.finds_native_classes() {
            format!("dart.adoptNative({recv})")
        } else {
            recv.into_owned()
        }
    }

    /// `recv` as first read, and again. A name without a property'''))
sub('crates/emit_js/src/call.rs',('''                    "({r} = {}, {a} = [{}], dart.isJsInterop({r}) ? {r}{access}(...{a}) : {other})",
                    recv.at(P_ASSIGN),
''','''                    "({r} = {}, {a} = [{}], dart.isJsInterop({r}) ? {r}{access}(...{a}) : {other})",
                    self.with_native_class(recv),
'''))
done('js400.diff')
