const dynamic dyn = 'a';
const a = [...dyn];
const b = [if (dyn) 1];
const c = {if (dyn) 1: 2};
class A { final Object? x; const A(this.x); }
const d = A([if (dyn) 1]);
const e = [[if (dyn) 1]];
void f([Object? o = const [if (dyn) 1]]) {}
@A([if (dyn) 1]) void g() {}
enum E { a([if (dyn) 1]); const E(this.x); final Object? x; }
const h = [if (const bool.fromEnvironment('q')) 1];
const String? n = null;
const i = [if (n == null) 1, if (dyn is String) 2, if (dyn as bool) 3];
void main() {}
