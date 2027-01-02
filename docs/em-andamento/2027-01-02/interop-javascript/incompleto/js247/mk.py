"""mk.py [TREE]: js247.diff (part 1) over lote 5 v19 with lote6"""
import subprocess,os,glob,sys
R='$DISK/MyRustProjects/dartforge'; H=R+'/target/tmp-macrust/h7/j247b'; T=sys.argv[1] if len(sys.argv)>1 else '429f366e3043a2e18c1aa7e8e00ef0e3b6974ce9'
env=dict(os.environ,GIT_INDEX_FILE=H+'/idx')
def git(*a,**k): return subprocess.run(['git','-C',R,*a],capture_output=True,text=True,check=True,env=env,**k).stdout
show=lambda f:git('show',f'{T}:{f}')
new={}
for f in subprocess.run('cd b && find . -name "*.rs"',shell=True,cwd=H,capture_output=True,text=True).stdout.split():
    b=open(f'{H}/b/{f}').read(); a=f'{H}/a/{f}'
    if os.path.exists(a) and open(a).read()==b: continue
    if os.path.exists(a): assert show(f[2:])==open(a).read(),f
    new[f[2:]]=b
new['crates/emit_js_production/tests/dynamic_uses.rs']=open(H+'/new/dynamic_uses_test.rs').read()
for f in glob.glob(H+'/case/10*.dart'): new['corpus/js/'+os.path.basename(f)]=open(f).read()
p='crates/differential/production_levels.tsv'
new[p]=show(p).rstrip('\n')+'''
3	1040_every_dynamic_use	dynamic-call argument check	a wrong value or type argument given to a dynamic call is no longer checked: the operators and `add` of natives take it, and `o.p++` of an object with `noSuchMethod` writes the text it got
3	1049_dynamic_uses_that_fail_a_check	dynamic-call argument check	every line passes a value of the wrong type to a method, a setter, an operator or a field through `dynamic`, which is no longer checked, as in dart2js
'''
p='docs/JS-PRODUCAO-VELOCIDADE.md'
new[p]=show(p).rstrip('\n')+'''

## 17. Usos de `dynamic` sem procurar o membro a cada chamada

`o.f(7)`, com `o` `dynamic`, era `dart.dsend(o, "f", [7])`: a cada chamada o
runtime procurava a assinatura pelo nome, comparava os argumentos com ela e
chamava com `apply`. O dart2js decide isso ao compilar: o nome da chamada traz a
quantidade de argumentos e os nomes dos nomeados (`o.f$1(7)`), cada classe tem um
método com esse nome, e `Object` responde pelos que não têm. Aqui é o mesmo, com
um símbolo no lugar do nome (`emit_js/src/dynamic_uses.rs`):

* quem chama: `(o ?? t$dn)[t$dcf$3a1](7)`. `t$dn` faz o papel de `null`;
* a classe: `[t$dcf$3a1](a0) { return this.f(…a0…); }`, só para as formas que o
  programa usa e o membro aceita, com a checagem do tipo que o runtime fazia
  (`-O3` e `-O4` não a fazem). `JSArray`, `JSString` e `JSNumber` levam as suas
  para os protótipos do JavaScript, como os outros membros;
* o resto: o símbolo tem em `Object.prototype` uma função que faz a chamada pelo
  runtime. Falta de método na classe nunca é erro, só o caminho de antes.

Um objeto do JavaScript pode não ter o nosso `Object.prototype` (outra página,
`Object.create(null)`). O programa que importa `dart:js*`, `dart:html` e as
parecidas testa a busca: `(f = (o ?? t$dn)[k], f !== void 0 ? f.call(o, 7) :
t$do[k].call(o, 7))`.

Quem escreve a chamada registra o uso (`ModState::dynamic_use`); os usos de uma
emissão dão os métodos das classes da seguinte, e o mundo fechado só termina
quando uma emissão não mostra uso novo. Ficam no caminho de antes: método
genérico, chamada com argumentos de tipo, chamada de um valor (`f(7)`, ou `o.f(7)`
com `f` um getter), membro arrancado e nome privado do SDK. Um nome que nenhuma
classe tem nem chega à busca: o texto é o de antes.

`DARTFORGE_JSPROD_DYNAMIC_STUBS=0` volta a `dart.dsend`, `dart.dload` e
`dart.dput`. Testes: `dynamic_uses.rs` (o texto) e `corpus/js` 1040, 1048 e 1049.
'''
git('read-tree',T)
for f,s in new.items():
    h=git('hash-object','-w','--stdin',input=s).strip(); git('update-index','--add','--cacheinfo',f'100644,{h},{f}')
t=git('write-tree').strip(); d=git('diff','--no-color',T,t); open(H+'/js247.diff','w').write(d)
git('read-tree',T); subprocess.run(['git','-C',R,'apply','--cached','--whitespace=error-all',H+'/js247.diff'],check=True,env=env)
assert git('write-tree').strip()==t; print('tree',t); print(git('diff','--stat',T,t))
