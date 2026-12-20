// `value(args)` where the static type of `value` is an extension type with a
// `call` method: the method is the extension type's, not the representation's
// (which has none, or another one). Through a local, a parameter, a field, a
// getter, a top-level variable, a call result, an index, `?.`, the implicit
// `this`, with type arguments, and with `call` inherited from another extension
// type (whose type arguments are the ones the receiver's type implements).
class Node {
  Node(this.value);
  Object? value;
}

class Reader {
  Object? call() => 'reader';
}

extension type State<T>._(Node _node) implements Object {
  T value() => _node.value as T;
}

extension type Tree<T>._(Node _node) implements Object {
  Tree(T v) : _node = Node(v);
  State<T> call() => _node as State<T>;
  Tree<R> cast<R>() => _node as Tree<R>;
  Object? self() => this().value();
}

extension type Typed<T>._(Reader _reader) implements Reader {
  T call() => _reader() as T;
}

extension type Adder(int n) {
  int call(int a, [int b = 0, int c = 0]) => n + a + b + c;
  String named({required String prefix}) => '$prefix$n';
}

extension type Generic<T>(List<T> items) {
  Map<K, T> call<K>(K key) => {key: items.first};
  Type get element => T;
}

extension type Pair<E>(List<List<E>> all) implements Generic<List<E>> {}

// Reached by casts only: no constructor runs, and only `view()` names `call`.
extension type BaseView._(Node _node) {
  String call([String suffix = '']) => 'view of ${_node.value}$suffix';
}

extension type View._(Node _node) implements BaseView {}

class Form {
  final Tree<String> tree = Tree('field');
  Tree<int> get count => Tree(7);
  Tree<String>? missing;
  Tree<String>? present = Tree('present');
  String own() => tree().value() + '/' + count().value().toString();
}

final Tree<bool> top = Tree(true);

Tree<double> make() => Tree(1.5);

String read(Tree<String> t) => t().value();

void main() {
  final local = Tree('local');
  print(local().value());
  print(read(Tree('parameter')));
  final form = Form();
  print(form.tree().value());
  print(form.count().value() + 1);
  print(form.own());
  print(form.missing?.call().value());
  print(form.present?.call().value());
  print(top().value());
  print(make()().value());
  print([Tree('a'), Tree('b')][1]().value());
  print(local.self());
  print((local)().value().length);
  print(Typed<String>._(Reader())());
  final add = Adder(10);
  print([add(1), add(1, 2), add(1, 2, 3)]);
  print(add.named(prefix: '<'));
  print(Generic([1, 2])('k'));
  print(Generic([1, 2])<Object>('k') is Map<String, int>);
  print(Generic([1, 2])<Object>('k') is Map<Object, int>);
  final pair = Pair<int>([
    [1],
    [2]
  ]);
  print(pair('p'));
  print(pair('p') is Map<String, List<int>>);
  print(pair('p') is Map<String, List<String>>);
  print(pair.element);
  try {
    Tree<Object>(3).cast<String>()().value();
  } on TypeError {
    print('type error');
  }
  final view = Node('cast') as View;
  print([view(), view('!')]);
  Form? absent;
  print(absent?.tree().value());
  absent = form;
  print(absent?.tree().value());
}
