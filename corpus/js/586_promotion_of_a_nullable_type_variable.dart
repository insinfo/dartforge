// prod-list-class: 2, 3, 6, 7, 10, 11, 14, 16, 23, 24, 25, 26, 27, 28, 31, 32, 33, 34, 35, 36, 39, 40, 41, 43, 44, 45, 46: dart2js cannot be the reference, because a list literal of a top type is `JSArray<dynamic>` there (UP100).
// `x is int?`, with `T? x`, promotes `x` to `T? \& int?`.
extension on Object? { int get tag => 1; }
extension on int? { int get tag => 2; }
void a<T>(T? x) { if (x is int?) print(x.tag); }
List<S> k<S>(S x) => <S>[x];
void f<T>(T? x) { if (x is int?) { var y = x; print(k(y).runtimeType); print(k(x).runtimeType); y = null; print(x?.isEven); x = null; print(x); } }
void g<T>(T? x) { if (x is int?) { if (x != null) { var y = x; print(k(y).runtimeType); print(x + 1); print(k(x).runtimeType); } } }
void h<T>(T? x) { if (x is num?) { if (x is int?) { print(x?.isEven); if (x is int) print(x.isEven); } print(x ?? 7); } }
void m<T>(T? x) { if (x is T) { print(k(x).runtimeType); } if (x is Object?) print(k(x).runtimeType); if (x is dynamic) print(k(x).runtimeType);}
void n<T>(T? x) { T? y = x; while (y is int?) { print(y?.sign); y = 'q' as T?; } print(y); }
void o<T>(T? x) { if (x is! int?) return; Object? w = x; int? v = x; print([v, w, x].runtimeType); final c = true ? x : 3; print(k(c).runtimeType); final d = true ? x : null; print(k(d).runtimeType); }
void p<T>(T? x) { if (x is List<int>?) { for (var e in x ?? []) print(e.isEven); print([...?x].runtimeType); switch (x) { case null: print('n'); case List(first: var a, length: 2): print(k(a).runtimeType); default: } } }
void r<T extends (int, {String s})>(T x) { if (x case (var a, s: var b)) { print(k(a).runtimeType); print(k(b).runtimeType); } }
Future<void> q<T>(T? x) async { if (x is Future<int>?) { var r = await x; print(k(r).runtimeType); } }
void main() async {
  a<Object>(1);
  f<Object>(1); f<int>(null); f<Object?>(1); g<Object>(1); h<Object>(1); h<Object>(null); h<num>(2.5);
  m<int>(1); m<int?>(null); n<Object>(1); o<Object>(2); o<int>(null);
  p<Object>([1, 2]); p<List<int>>(null);
  r<(int, {String s})>((1, s: 'z'));
  await q<Object>(Future.value(1)); await q<Future<int>>(null);
}
