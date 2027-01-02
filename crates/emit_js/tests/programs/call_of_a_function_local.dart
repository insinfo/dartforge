// A call of a local of type `Function` checks its arguments and the use of its result,
// which is `dynamic`, also where the function that the local has is known.
T id<T>(T x) => x;
Type bound<S extends num>(S x) => S;
int inc(int x) => x + 1;

void t(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on TypeError {
    print('$name type error');
  }
}

void main() {
  t('argument', () {
    Function? f;
    f = inc;
    return f('a');
  });
  t('dynamic argument', () {
    Function? f;
    f = inc;
    dynamic a = 2.5;
    return f(a);
  });
  t('type argument', () {
    Function? f;
    f = id;
    return f<int>('a');
  });
  t('bound', () {
    Function? f;
    f = bound;
    return f('a');
  });
  t('result', () {
    Function? f;
    f = inc;
    String s = f(1);
    return s;
  });
  t('generic result', () {
    Function? f;
    f = id;
    String s = f(1);
    return s;
  });
  t('literal', () {
    Function? f;
    f = (x) => x;
    int r = f('a');
    return r;
  });
  t('list', () {
    Function? f;
    f = (List<int> l) => l.length;
    return f([1]);
  });
  t('right', () {
    Function? f;
    f = inc;
    int r = f(1);
    return r;
  });
}
