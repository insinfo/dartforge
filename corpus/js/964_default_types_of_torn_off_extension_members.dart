// A member of an extension or extension type used as a value and called without type arguments: the default
// types are those of the declaration, where the parameters of the extension have their own default types
// (`List<dynamic>` in `T<int>(1).list`, which breaks the bound). In a class they are its type arguments.
extension type T<Z>(Object? i) {
  void list<Y extends List<Z>>() => print('$Z $Y');
  void plain<Y extends Z>() => print('$Z $Y');
  void function<Y extends void Function(Z)>() => print('$Z $Y');
  void result<Y extends Z Function()>() => print('$Z $Y');
  void chain<W extends List<Z>, Y extends Map<Z, W>>() => print('$Z $Y $W');
  void free<Y extends num, W>() => print('$Z $Y $W');
  void own<Y extends Comparable<Y>>() => print('$Z $Y');
}
extension type B<Z extends num, V extends List<Z>>(Object? i) {
  void list<Y extends List<Z>>() => print('$Z $V $Y');
  void map<Y extends Map<Z, V>>() => print('$Z $V $Y');
  void function<Y extends void Function(Z)>() => print('$Z $V $Y');
}

extension type F<Z extends void Function(Z)>(Object? i) {
  void list<Y extends List<Z>>() => print('$Y');
}

extension X<Z> on List<Z> {
  void list2<Y extends List<Z>>() => print('$Z $Y');
  void plain2<Y extends Z>() => print('$Z $Y');
}

class C<Z> {
  void list<Y extends List<Z>>() => print('$Z $Y');
  Function get closure => <Y extends Map<Z, Z>>() => print('$Z $Y');
}

void call(String name, Object? f) {
  final dynamic d = f;
  try {
    d();
  } on TypeError {
    print('$name TypeError');
  }
}

void all<Z>() {
  final t = T<Z>(0);
  call('list', t.list);
  call('plain', t.plain);
  call('function', t.function);
  call('result', t.result);
  call('chain', t.chain);
  call('free', t.free);
  call('own', t.own);
  final l = <Z>[];
  call('list2', l.list2);
  call('plain2', l.plain2);
  call('class', C<Z>().list);
  call('closure', C<Z>().closure);
  void local<Y extends List<Z>>() => print('$Z $Y');
  call('local', local);
}

void main() {
  all<int>();
  all<dynamic>();
  all<Object?>();
  all<Object>();
  all<void>();
  all<Never>();
  call('list', B<num, List<num>>(0).list);
  call('map', B<num, List<num>>(0).map);
  call('function', B<num, List<num>>(0).function);
  call('list', B<int, List<int>>(0).list);
  call('map', B<int, List<int>>(0).map);
  call('function', B<int, List<int>>(0).function);
  call('F', F<Never>(0).list);
  call('F', F<void Function(Object?)>(0).list);
  final dynamic f = T<int>(0).list;
  f<List<int>>();
  f<List<Never>>();
  try {
    f<List<num>>();
  } on TypeError {
    print('TypeError');
  }
  final Function g = T<Object?>(0).list;
  g();
  Function.apply(T<Object?>(0).list, []);
  // The static type decides here, and not the default types.
  T<int>(0).list();
  B<int, List<int>>(0).map();
  <int>[].list2();
}
