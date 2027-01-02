abstract class I<T> {
  void _put([T x]);
  void _named({T x});
  void _plain([String x]);
  void _given([covariant String x = 'a']);
  void _generic<S extends T>([T x]);
}

void show(void Function() body) {
  try {
    body();
  } on TypeError {
    print('TypeError');
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  }
}

void invoke(I<Object> x) {
  show(() => x._put());
  show(() => x._put('a'));
  show(() => x._put(1));
  show(() => x._named());
  show(() => x._named(x: 'a'));
  show(() => x._named(x: 1));
  show(() => x._plain());
  show(() => x._given());
  show(() => x._given('b'));
  show(() {
    final dynamic f = (x as dynamic)._generic;
    print('bound');
    f();
  });
  show(() => (x as dynamic)._generic());
}
