import 'dart:async' deferred as d show Future, Completer, Zone;
import 'dart:math' as math;
const dynamic dyn = 'a'; const s = 'a'; const i = 3; const li = [1]; const b = true; const String? ns = null;
final fin = 1; int v = 0; int get g => 1; int fn(int x) => x; T id<T>(T x) => x;
class C { const C([this.v = 0]); C.plain() : v = 0; const factory C.f() = C; factory C.nf() => C(); final int v; int get ig => 1;
  static int sm() => 1; static final sf = 1; static int sv = 1; static int get sg => 1; static const sc = 1; static const cc = C(); }
class M { const M([this.o]); final Object? o; }
class G<T> { const G(); } typedef A = C; typedef AG = G<int>;
extension type const E1(int i) {} extension type E2(int i) {}
enum En { a, b }
extension X on int { static const xc = 1; static int xs() => 1; int get xg => 1; }
bool r0(Object? o) { if (o case const (true ? null : (C(dyn)))) return true; return false; }
bool r1(Object? o) { if (o case const (true ? null : (const C(dyn)))) return true; return false; }
bool r2(Object? o) { if (o case const (true ? null : (C.plain()))) return true; return false; }
bool r3(Object? o) { if (o case const (true ? null : (M(1 ~/ 0)))) return true; return false; }
bool r4(Object? o) { if (o case const (true ? null : (M('a'.isEmpty)))) return true; return false; }
bool r5(Object? o) { if (o case const (true ? null : ([1 ~/ 0]))) return true; return false; }
bool r6(Object? o) { if (o case const (true ? null : (const [1 ~/ 0]))) return true; return false; }
bool r7(Object? o) { if (o case const (true ? null : ({1, 1}))) return true; return false; }
bool r8(Object? o) { if (o case const (true ? null : (const {1, 1}))) return true; return false; }
bool r9(Object? o) { if (o case const (true ? null : ({1: 2, 1: 3}))) return true; return false; }
bool r10(Object? o) { if (o case const (true ? null : (const {1: 2, 1: 3}))) return true; return false; }
bool r13(Object? o) { if (o case const (true ? null : (s.isEmpty))) return true; return false; }
bool r14(Object? o) { if (o case const (true ? null : (fn(1)))) return true; return false; }
bool r15(Object? o) { if (o case const (true ? null : (fin))) return true; return false; }
bool r16(Object? o) { if (o case const (true ? null : (() => 1))) return true; return false; }
bool r18(Object? o) { if (o case const (true ? null : (v = 1))) return true; return false; }
bool r19(Object? o) { if (o case const (true ? null : ([if (dyn) 1]))) return true; return false; }
bool r20(Object? o) { if (o case const (true ? null : ([...dyn]))) return true; return false; }
bool r22(Object? o) { if (o case const (true ? null : ([if ('a'.isEmpty) 1]))) return true; return false; }
bool r23(Object? o) { if (o case const (true ? null : ([...'a'.codeUnits]))) return true; return false; }
bool r24(Object? o) { if (o case const (true ? null : ({1: 'a'.isEmpty}))) return true; return false; }
bool r25(Object? o) { if (o case const (true ? null : ({'a'.isEmpty: 1}))) return true; return false; }
bool r26(Object? o) { if (o case const (true ? null : ((C.sv, C.sf)))) return true; return false; }
bool r27(Object? o) { if (o case const (true ? null : (M(C.sf)))) return true; return false; }
bool r28(Object? o) { if (o case const (true ? null : ([C.sf]))) return true; return false; }
bool r29(Object? o) { if (o case const (true ? null : (const [C.sf]))) return true; return false; }
bool r30(Object? o) { if (o case const (true ? null : (const M('a'.isEmpty)))) return true; return false; }
void main() {}
