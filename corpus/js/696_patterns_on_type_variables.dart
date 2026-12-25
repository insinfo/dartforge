// A list or map pattern takes its element types from the matched type only when that is the
// type of a class: a type variable, promoted or bounded, gives `Object?`.
List<S> k<S>(S x) => <S>[x];
void a<T>(T? x) {
  if (x is List<int>?) {
    switch (x) {
      case [var a, ...]:
        print(k(a).runtimeType);
      default:
        print('d');
    }
  }
}

void b<T>(T x) {
  if (x is List<int>) {
    switch (x) {
      case [var a, ...]:
        print(k(a).runtimeType);
      default:
        print('d');
    }
    if (x case [final a, ...]) print(k(a).runtimeType);
    final [c, ...] = x;
    print(k(c).runtimeType);
    var y = x;
    if (y case [final a, ...]) print(k(a).runtimeType);
    List<int> z = x;
    if (z case [final a, ...]) print(k(a).runtimeType);
    if (x case List(first: var a)) print(k(a).runtimeType);
    if (x case <int>[final a, ...]) print(k(a).runtimeType);
  }
}

void c<T extends List<int>>(T x) {
  switch (x) {
    case [var a, ...]:
      print(k(a).runtimeType);
    default:
      print('d');
  }
  final [c, ...] = x;
  print(k(c).runtimeType);
  if (x case List(first: var a)) print(k(a).runtimeType);
}

void d<T extends List<int>>(T? x) {
  if (x case [final a, ...]?) print(k(a).runtimeType);
  if ([x] case [[final a, ...]?]) print(k(a).runtimeType);
}

void e<T>(T x) {
  if (x is Map<String, int>) {
    if (x case {'a': var a}) print(k(a).runtimeType);
    final {'a': c} = x;
    print(k(c).runtimeType);
  }
}

void f<T extends Map<String, int>>(T x) {
  if (x case {'a': var a}) print(k(a).runtimeType);
}

void g<T>(T x) {
  if (x is List<int>) {
    if (x case [_, ...var r]) print(k(r).runtimeType);
    if (x case [var a, 2]) print(k(a).runtimeType);
  }
}

void h<T extends (int, {String s})>(T x) {
  if (x case (var a, s: var b)) print([k(a).runtimeType, k(b).runtimeType]);
}

void main() {
  a<Object>([1]);
  a<List<int>>(null);
  b<Object>([1]);
  c<List<int>>([1]);
  d<List<int>>([1]);
  e<Object>({'a': 1});
  f<Map<String, int>>({'a': 1});
  g<Object>([1, 2]);
  h<(int, {String s})>((1, s: 'z'));
}
