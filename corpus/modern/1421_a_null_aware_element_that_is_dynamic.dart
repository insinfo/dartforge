// `?e` with a `dynamic` `e`: what is not null is converted to the type of the literal when
// it is added, also when nothing uses the literal. N441.
void attempt(String name, Object? Function() body) {
  try {
    print('$name ${body()}');
  } on TypeError {
    print('$name TypeError');
  }
}

dynamic told(dynamic v) {
  print('told $v');
  return v;
}

List<E> typed<E>(dynamic d) => <E>[?d];

void main() {
  for (final dynamic d in <dynamic>['a', null, 1]) {
    attempt('list', () => <int>[?d]);
    attempt('list of String', () => <String>[?d]);
    attempt('list of anything', () => <Object?>[?d]);
    attempt('set', () => <int>{?d});
    attempt('key', () => <int, int>{?d: 1});
    attempt('value', () => <int, int>{1: ?d});
    attempt('in an if', () => <int>[if (d != 1) ?d else 2]);
    attempt('in a for', () => <int>[for (final x in [d]) ?x]);
    attempt('type variable', () => typed<int>(d));
    attempt('unused', () {
      <int>[?d];
      return 'done';
    });
    attempt('unused set', () {
      <String>{?d};
      return 'done';
    });
    attempt('in order', () => <int>[?told(d), ?told(2)]);
  }
}
