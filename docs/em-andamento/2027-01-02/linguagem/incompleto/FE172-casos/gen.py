cells = ["[1 ~/ 0]","<int>{1 ~/ 0}","<int, int>{1: 1 ~/ 0}","<int, int>{1 ~/ 0: 1}","(1 ~/ 0,)","(a: 1 ~/ 0)","[[1 ~/ 0]]","[...[1 ~/ 0]]",
"[if (1 ~/ 0 == 0) 1]","[if (true) 1 ~/ 0]","[...<int>{1, 1}]","<int>{1, 1}","<int, int>{1: 1, 1: 2}","P(1 ~/ 0)","P(1)","P([1 ~/ 0])","[P(1 ~/ 0)]","[P(1)]","Q()","[Q()]",
"[1]","[y]","[f()]","[() {}]","f()","true ? [1 ~/ 0] : 1","('${1 ~/ 0}')","'${[1 ~/ 0]}'","[1 ~/ 0][0]","[1].length","(1 ~/ 0,).$1","[if (y > 0) 1]","[for (var i in [1]) i]",
"R(-1)","[R(-1)]","const [1 ~/ 0]","[const P(1 ~/ 0)]","P.new","[P.g(1)]","[S<int>(1)]","<num>[1 ~/ 0]","[null ?? 1 ~/ 0]","[...?null]","[...1 as dynamic]","identical([1], [1]) ? 1 : 1 ~/ 0","[T]","[deep]","[bad]","bad","[1 as String]", "[D.values]","P({1: [1 ~/ 0]})"]
head = """class P { final Object? p; const P(this.p); factory P.g(Object? x) => P(x); }
class Q {}
class R { final int r; const R(this.r) : assert(r > 0); }
class S<T> { final T s; const S(this.s); }
enum D { a }
int y = 1;
const deep = 3;
const bad = 1 ~/ 0;
Object? f() => 1;
"""
def w(name, decl, tail):
    open(name + ".dart", "w").write(head + "".join(decl.format(i=i, c=c.replace("[T]", "[int]") ) + "\n" for i, c in enumerate(cells)) + tail + "void main() {}\n")
w("a", "class C{i} {{{{ const C{i}(); final Object? v = {c}; }}}}".replace("{{{{","{{").replace("}}}}","}}"), "")
w("b", "class C{i} {{ const C{i}(); final Object? v = {c}; }} const o{i} = C{i}();", "")
w("c", "enum E{i} {{ x; final Object? v = {c}; }}", "")
w("d", "class C{i} {{ C{i}(); final Object? v = {c}; }}", "")
w("e", "class C{i} {{ const C{i}(); final v = {c}; }} const o{i} = C{i}();", "")
w("g", "class C{i} {{ const C{i}(); late final Object? v = {c}; }}", "")
