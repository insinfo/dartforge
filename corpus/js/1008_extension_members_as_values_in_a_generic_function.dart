// A member of a generic extension kept as a value inside a generic function and called without
// type arguments: its own default types follow the position of each parameter.
typedef Con<X> = void Function(X);

extension X<Z> on List<Z> {
  void raw<Y extends List<Z>>() => print('raw $Z $Y');
  void contra<Y extends void Function(Z)>() => print('contra $Z $Y');
  void cycle<Y extends void Function(Y)>() => print('cycle $Z $Y');
  void alias<Y extends Con<Z>, W extends List<Y>>() => print('alias $Z $Y $W');
  void other<W extends num, Y extends Map<Z, W>>() => print('other $Z $W $Y');
}

extension N<Z extends num> on Map<Z, Z> {
  void bound<Y extends List<Z>>() => print('bound $Z $Y');
  void contraBound<Y extends void Function(Z)>() => print('contraBound $Z $Y');
}

extension type T<Z>(Object? i) {
  void nested<Y extends void Function(void Function(Z))>() =>
      print('nested $Z $Y');
}

void call(String name, Object? f) {
  final dynamic d = f;
  try {
    d();
  } on TypeError {
    print('$name TypeError');
  }
}

void all<A>(List<A> list) {
  final raw = list.raw;
  final contra = list.contra;
  Object? cycle = list.cycle;
  final kept = [list.alias, X<A>(list).other];
  call('raw', raw);
  call('contra', contra);
  call('cycle', cycle);
  for (final f in kept) {
    call('kept', f);
  }
  call('nested', T<A>(0).nested);
  void Function() later() => list.raw;
  later()();
  void inner<B extends A>(List<B> other) {
    call('inner raw', other.raw);
    call('inner contra', other.contra);
    call('outer raw', list.raw);
  }

  inner<A>(list);
}

void numbers<A extends num>(Map<A, A> map) {
  final bound = map.bound;
  final contra = map.contraBound;
  call('bound', bound);
  call('contraBound', contra);
}

void main() {
  all<int>([]);
  all<num>([]);
  all<dynamic>([]);
  all<Object?>([]);
  all<Never>([]);
  all<List<int>>([]);
  numbers<int>({});
  numbers<num>({});
  numbers<Never>({});
}
