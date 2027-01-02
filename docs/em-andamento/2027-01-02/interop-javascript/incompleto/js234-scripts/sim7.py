"""sim.py: a copy of the SDK 3.6.2 (links) whose runtime has the new texts of js234.diff, for the published compiler. The classes of the browser go through
registerNative by their name, as the emitter does not write it yet."""
import os,re,sys
J='target/tmp-macrust/h7/j234/'; SDK='$DISK/tools/dart/3.6.2/dart-sdk/'
RT='_internal/js_dev_runtime/private/ddc_runtime/'
def link(a,b):
    os.makedirs(b,exist_ok=True)
    for n in os.listdir(a):
        if not os.path.lexists(b+'/'+n): os.symlink(a+'/'+n,b+'/'+n)
def own(d):  # makes lib/d a folder of its own
    p=J+'sim7/lib'
    for part in ['']+d.strip('/').split('/'):
        p=p+('/'+part if part else ''); 
        if os.path.islink(p): os.unlink(p)
        link(SDK+p[len(J+'sim7/'):],p)
os.makedirs(J+'sim7',exist_ok=True); own(RT); 
if not os.path.lexists(J+'sim7/version'): os.symlink(SDK+'version',J+'sim7/version')
exec(open('target/tmp-js-ssa/out/simpatch.py').read().split("a=open(D+")[0].replace("D=sys.argv[1]+'/crates/emit_js/src/'","D=J+'t7n/crates/emit_js/src/'"))
a=open(D+'sdk_patches.rs',encoding='utf-8').read(); c=consts(a); new=table(a,c)
b=open(J+'t7b/crates/emit_js/src/sdk_patches.rs',encoding='utf-8').read(); old=table(b,consts(b))
mine=[p for p in new if p not in old]; print(len(mine),'patches of the diff')
i=a.index('r##"((classes, key, install')+4; native=a[i:a.index('"##',i)]
files={}
for sw,f,o,w in mine:
    t=files.get(f) or open(SDK+'lib/'+f).read(); assert t.count(o)==1,(f,t.count(o),o[:80]); files[f]=t.replace(o,w)
t=files[RT+'classes.dart']
def r(a,b):
    global t
    assert t.count(a)==1,(t.count(a),a[:80]); t=t.replace(a,b)
r("final _extensionMap = JS('', 'new Map()');\n","final _extensionMap = JS('', '(new Map())');\n\nfinal _nativeClassByTag = JS('', r'''"+native+"(#, #, #, true, #)''', _extensionMap, _extensionType, _applyExtension, _objectType);\n")
r("registerExtension(name, dartExtType) {\n","""registerExtension(name, dartExtType) {
  if (JS<bool>('!', r'!/^(Array|ArrayBuffer|SharedArrayBuffer|BigInt|Boolean|DataView|Date|Error|Float32Array|Float64Array|Function|Int16Array|Int32Array|Int8Array|Map|Number|Object|Promise|RangeError|RegExp|Set|String|Symbol|TypeError|Uint16Array|Uint32Array|Uint8Array|Uint8ClampedArray)$/.test(#)', name)) {
    return registerNative(name, dartExtType);
  }
""")
r("    return registerExtension(name, type);\n","    JS('', 'console.log(\"no tags\")');\n")
files[RT+'classes.dart']=t
for f,t in files.items():
    p=J+'sim7/lib/'+f
    if os.path.lexists(p): os.unlink(p)
    open(p,'w').write(t); print(f,len(t))
