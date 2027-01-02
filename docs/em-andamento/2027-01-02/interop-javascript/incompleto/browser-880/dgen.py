"""dgen.py (after gen.py): the same programs with the use, and with the whole of it, in a deferred part: dcells/, dnames.txt and dall.dart"""
import os,re,shutil
here=os.path.dirname(os.path.abspath(__file__)); src=open(here+'/gen.py').read(); ns={'__file__':here+'/gen.py'}
exec(src[:src.index("own=lambda")]+src[src.index("IGN="):src.index("names=[]")],ns); R,U,cell,IGN,HTML=ns['R'],ns['U'],ns['cell'],ns['IGN'],ns['HTML']
shutil.rmtree(here+'/dcells',ignore_errors=True); os.mkdir(here+'/dcells'); names=[]
routes=['query','nodeList','click','target','custom','message','external','otherWindow','rule','fetch','options','context','detail','dartJs','rects','sheet']; uses=['is','as','switch','dynamic','type','typeEqual','text','error','identity','interface','generic']
for r in routes:
    for u in uses:
        for late in ('use','all','seen'):
            n=f'{r}_{u}_{late}'; names.append(n)
            get=f"{R[r]['top']}\nFuture<Object?> get() async {{\n  {R[r]['body']}\n}}\n"; run=lambda x: f"Future<void> run({x}) async {{\n"
            seen='' if late=='use' else "  final dynamic d = x;\n  try {\n    print(d.bubbles);\n  } on NoSuchMethodError {\n    print('none');\n  }\n  print(x is Map);\n"
            head=IGN+HTML+R[r]['imports']
            if late!='all':
                main=f"{head}import '{n}_part.dart' deferred as part;\n\n{get}\nFuture<void> main() async {{\n  final x = await get();\n{seen}  await part.loadLibrary();\n  await part.run(x, get);\n  print('END');\n}}\n"
                part=f"{head}\n{run('Object? x, Future<Object?> Function() get')}  {cell(r,u)}\n}}\n"
            else:
                main=f"{IGN}import '{n}_part.dart' deferred as part;\n\nFuture<void> main() async {{\n  await part.loadLibrary();\n  await part.run();\n  print('END');\n}}\n"
                part=f"{head}\n{get}\n{run('')}  final Object? x = await get();\n  {cell(r,u)}\n}}\n"
            open(f'{here}/dcells/{n}.dart','w').write(main); open(f'{here}/dcells/{n}_part.dart','w').write(part)
open(here+'/dnames.txt','w').write('\n'.join(names)+'\n'); print(len(names))
