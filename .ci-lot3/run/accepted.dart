import 'lib.dart' deferred as d;
import 'lib.dart' as p;
@p.C(1) @p.c @p.C.k @p.X.two()
void main() async { await d.loadLibrary(); print(d.C(1).a); print(d.c); g(1); }
class e { final int d; const e(this.d); static const c = 1; }
@e(1) @e.c
void g(int d) { @e(2) var x = d; print(x); }
