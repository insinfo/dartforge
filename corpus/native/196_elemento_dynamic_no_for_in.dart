// Each element of a `for`-`in` whose iterable has `dynamic` elements is cast to
// the type of the loop variable, also through a subtype of `Iterable` or a `Stream`.
import 'dart:collection';

class L<T, U> extends ListBase<U> {
  final List<U> v;
  L(this.v);
  int get length => v.length;
  set length(int n) {}
  U operator [](int i) => v[i];
  void operator []=(int i, U x) {}
}

class D extends L<int, dynamic> {
  D() : super([1]);
}

void t(String n, void Function() f) {
  try {
    f();
    print('$n ok');
  } on TypeError {
    print('$n TE');
  }
}

Future<void> ta(String n, Future<void> Function() f) async {
  try {
    await f();
    print('$n ok');
  } on TypeError {
    print('$n TE');
  }
}

String gs = '';
int gi = 0;
void main() async {
  t('set', () {
    for (String s in <dynamic>{1}) {}
  });
  t('queue', () {
    for (String s in Queue<dynamic>.of([1])) {}
  });
  t('user', () {
    for (String s in L<String, dynamic>([1])) {}
  });
  t('user2', () {
    for (int s in L<String, dynamic>([1])) {}
  });
  t('userd', () {
    for (String s in D()) {}
  });
  t('keys', () {
    for (String s in <dynamic, int>{1: 1}.keys) {}
  });
  t('setx', () {
    String s;
    for (s in <dynamic>{1}) {}
  });
  t('setg', () {
    for (gs in <dynamic>{1}) {}
  });
  t('seti', () {
    int i;
    for (i in <dynamic>{'a'}) {}
  });
  t('listx', () {
    int i;
    for (i in <dynamic>['a']) {}
  });
  t('listg', () {
    for (gi in <dynamic>['a']) {}
  });

  t('lit', () {
    [
      for (String s in <dynamic>{1}) 1
    ];
  });
  t('bound', () {
    void f<T extends Set<dynamic>>(T x) {
      for (String s in x) {}
    }

    f({1});
  });
  await ta('stream', () async {
    await for (String s in Stream<dynamic>.value(1)) {}
  });
  await ta('streami', () async {
    int i;
    await for (i in Stream<dynamic>.value('a')) {}
  });
  await ta('streamg', () async {
    await for (gs in Stream<dynamic>.value(1)) {}
  });
  await ta('streaml', () async {
    [await for (String s in Stream<dynamic>.value(1)) 1];
  });
  await ta('streamok', () async {
    await for (String s in Stream<dynamic>.value('q')) {
      print(s);
    }
  });
  await ta('null', () async {
    await for (String s in Stream<dynamic>.value(null)) {}
  });
}
