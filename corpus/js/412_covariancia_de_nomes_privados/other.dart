import 'main.dart';

abstract class OtherTaker<T> {
  String _m(T x);
}

class OtherPlain {
  String _m(int x) => 'other.m$x';
  int _s = 10;
}

class OtherOverPlain extends Plain {
  String _m(int x) => 'other.m$x';
  String _n(String x) => 'other.n$x';
  String _k(String x) => 'other.k$x';
  int _s = 20;
}

mixin OtherMixin {
  String _m(String x) => 'mixin.m$x';
  String _n(String x) => 'mixin.n$x';
  String _k(covariant String x) => 'mixin.k$x';
  String _s = 'mixin';
}

class OtherGeneric<T> {
  String _m(T x) => 'generic.m$x';
  String _n(T x, {T? y}) => 'generic.n$x,$y';
  String _k(covariant Object x) => 'generic.k$x';
  T? _s;
  String _g<X extends T>(X x) => 'generic.g$x';
}

@pragma('dart2js:never-inline')
String takenOther(OtherTaker<Object> t, Object x) => tried(() => t._m(x));

@pragma('dart2js:never-inline')
String otherOf(OtherGeneric<Object> g, Object x) {
  g._s = x;
  return '${g._m(x)} ${g._n(x, y: x)} ${g._k(x)} ${g._s}';
}
