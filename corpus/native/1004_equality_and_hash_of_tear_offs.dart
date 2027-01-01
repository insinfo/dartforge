// Two tear-offs that are equal have the same hash code: of the class, of `super`, of a
// mixin, generic, static, of an extension (each one only equal to itself), of values.
class Base {
  int m(int x) => x;
  int n(int x) => x;
  T g<T>(T x) => x;
}

mixin Mix on Base {
  int Function(int) get fromMixin => super.m;
}

class Sub extends Base with Mix {
  @override
  int m(int x) => x + 1;
  int Function(int) get up => super.m;
  int Function(int) get upN => super.n;
  int Function(int) get own => m;
  int call(int x) => x;
}

extension Ext on Base {
  int e(int x) => x;
  U eg<U>(U x) => x;
}

extension type Id(int v) {
  int k(int x) => v + x;
}

class Noisy {
  @override
  bool operator ==(Object other) => true;
  @override
  int get hashCode => 1;
  int m(int x) => x;
}

int top(int x) => x;
T same<T>(T x) => x;

void main() {
  final a = Base(), b = Sub(), b2 = Sub();
  int local(int x) => x;
  final dynamic d = b;
  final makers = <String, Function Function()>{
    'a.m': () => a.m,
    'a.n': () => a.n,
    'b.m': () => b.m,
    'b.own': () => b.own,
    'b dynamic': () => d.m as Function,
    'b.up': () => b.up,
    'b.upN': () => b.upN,
    'b.n': () => b.n,
    'b.fromMixin': () => b.fromMixin,
    'b.call': () => b.call,
    'b2.m': () => b2.m,
    'a.g': () => a.g,
    'a.g<int>': () => a.g<int>,
    'a.g<num>': () => a.g<num>,
    'a.e': () => a.e,
    'a.eg<int>': () => a.eg<int>,
    'Id.k': () => Id(3).k,
    'noisy': () => Noisy().m,
    'top': () => top,
    'same<int>': () => same<int>,
    'same<num>': () => same<num>,
    'same': () => same,
    'local': () => local,
    'literal': () => (int x) => x,
    'toString': () => a.toString,
    'int': () => 5.gcd,
    'big': () => (1 << 62).gcd,
    'list': () => const [1].contains,
    'string': () => 'a'.contains,
  };
  final names = makers.keys.toList();
  final first = [for (final n in names) makers[n]!()], second = [for (final n in names) makers[n]!()];
  var broken = 0;
  for (var i = 0; i < names.length; i++) {
    final equal = [
      for (var j = 0; j < names.length; j++)
        if (first[i] == second[j]) names[j]
    ];
    for (var j = 0; j < names.length; j++) {
      if (first[i] == second[j] && first[i].hashCode != second[j].hashCode) {
        broken++;
        print('${names[i]} ${names[j]} differ');
      }
      if ((first[i] == second[j]) != (second[j] == first[i])) print('not symmetric');
    }
    // Spec: equal, for the receivers are identical. The VM compares the boxes.
    if (names[i] != 'big') print('${names[i]}: $equal');
    if (first[i].hashCode != first[i].hashCode) print('unstable');
  }
  print(broken);
}
