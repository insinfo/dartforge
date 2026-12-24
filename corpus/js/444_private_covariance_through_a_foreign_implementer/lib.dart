class A<T> {
  late final T _lf;
  late T _l;
  T? _f;
  num _plain = 1;
  covariant num _cov = 1;
  final List<T> _list = <T>[];
  set _setter(T v) {}
  T? get _getter => null;
  void _method(T v) {}
  void _optional([T? v]) {}
  void _named({T? v, int other = 0}) {}
  void _list2(List<T> v) {}
  void _function(void Function(T) f) {}
  void _generic<S extends T>(S v) {}
  int _int(int v) => v;
}

String kind(Object? Function() f) {
  try {
    return 'value ${f()}';
  } on TypeError {
    return 'TypeError';
  } on NoSuchMethodError {
    return 'NoSuchMethodError';
  }
}

void writes(String label, A<Object> a, Object v) {
  void show(String member, Object? Function() f) =>
      print('$label $member: ${kind(f)}');
  show('_l', () => a._l = v);
  show('_f', () => a._f = v);
  show('_f null', () => a._f = null);
  show('_plain', () => a._plain = 2);
  show('_cov', () => a._cov = 2.5);
  show('_setter', () => a._setter = v);
  show('_method', () => a._method(v));
  show('_optional', () => a._optional(v));
  show('_optional none', () => a._optional());
  show('_named', () => a._named(v: v));
  show('_named other', () => a._named(other: 1));
  show('_list2', () => a._list2(<Object>[]));
  show('_function', () => a._function((Object o) {}));
  show('_generic', () => a._generic<Object>(v));
  show('_int', () => a._int(1));
  show('reads', () => a._f);
  show('list', () => a._list);
  show('getter', () => a._getter);
}

void dynamicWrites(dynamic a) {
  print(kind(() => a._f = 's'));
  print(kind(() => a._f = 1));
  print(kind(() => a._plain = 's'));
  print(kind(() => a._method('s')));
  print(kind(() => a._method(1)));
  print(kind(() => a._int('s')));
  print(kind(() => a._method()));
}

void lateFinal(A<Object> a) => print(kind(() => a._lf = 1));
