// The static methods of an extension are constants in the initializers of a constant constructor,
// as those of a class: only the analyzer of Dart 3.6.2 refuses them.
import 'lib.dart' as p;

T top<T>(T x) => x;
class C { static T st<T>(T x) => x; }
extension Ext on String { static T st<T>(T x) => x; }
mixin M { static T st<T>(T x) => x; }
enum N { a; static T st<T>(T x) => x; }
extension type X(int i) { static T st<T>(T x) => x; }
class H1 { const H1() : f = top<int>; final Object f; }
class H2 { const H2() : f = C.st<int>; final Object f; }
class H3 { const H3() : f = Ext.st<int>; final Object f; }
class H4 { const H4() : f = M.st<int>; final Object f; }
class H5 { const H5() : f = N.st<int>; final Object f; }
class H6 { const H6() : f = X.st<int>; final Object f; }
class H7 { const H7() : f = Ext.st; final int Function(int) f; }
class H8 { const H8({this.f = Ext.st<int>}); final Object f; }
class H9 { const H9(); final Object f = Ext.st<int>; }
class H10 { const H10() : f = p.C.st<int>; final Object f; }
class H11 { const H11() : f = p.E.st<int>; final Object f; }
class H12 { const H12() : f = p.E.st, assert(p.C.st != Ext.st); final int Function(int) f; }
class H13 { const H13() : f = Alias.st<int>, g = p.top<int>; final Object f, g; }
class H14 { const H14(bool b) : f = b ? Ext.st<int> : C.st<int>; final Object f; }
class H15 extends H8 { const H15() : super(f: Ext.st<int>); }
class H16 extends H8 { const H16() : this.other(Ext.st<int>); const H16.other(Object f) : super(f: f); }
typedef Alias = C;
void main() {
  const all = [H1(), H2(), H3(), H4(), H5(), H6(), H7(), H8(), H9(), H10(), H11(), H12(), H13(), H14(true), H15(), H16()];
  for (final h in all) {
    print('${h.runtimeType.toString().isNotEmpty} ${((h as dynamic).f as int Function(int))(7)}');
  }
  print([const H3().f, const H7().f, const H8().f, const H9().f, const H14(true).f, const H15().f, const H16().f]
      .map((f) => identical(f, Ext.st<int>)));
  print(identical(const H11().f, const H12().f));
}
