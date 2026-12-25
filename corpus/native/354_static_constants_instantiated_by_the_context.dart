// The implicit instantiation of a generic function value that a static constant
// or variable holds, read through its class: also a torn-off constructor.
class Box<T> {
  final T value;
  Box(this.value);
  Box.named(this.value);
  static const create = Box.new;
  static const createNamed = Box.named;
  static final late_ = Box.new;
  static var variable = Box.new;
  static X same<X>(X x) => x;
  static const copy = same;
  static Box<X> Function<X>(X) get getter => Box.new;
}

typedef BI = Box<int> Function(int);
typedef Same = Box<int>;
const box = Box.new;

void t(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } catch (e) {
    print('$name caught $e');
  }
}

void main() {
  t('property', () {
    final BI x = Box.create;
    return '${x(1)} ${x.runtimeType}';
  });
  t('named', () {
    final BI x = Box.createNamed;
    return '${x(1)} ${x.runtimeType}';
  });
  t('final', () {
    final BI x = Box.late_;
    return '${x(1)} ${x.runtimeType}';
  });
  t('variable', () {
    final BI x = Box.variable;
    return '${x(1)} ${x.runtimeType}';
  });
  t('getter', () {
    final BI x = Box.getter;
    return '${x(1)} ${x.runtimeType}';
  });
  t('alias', () {
    final BI x = Same.create;
    return '${x(1)} ${x.runtimeType}';
  });
  t('function', () {
    final int Function(int) x = Box.copy;
    return '${x(1)} ${x.runtimeType}';
  });
  t('top level', () {
    final BI x = box;
    return '${x(1)} ${x.runtimeType}';
  });
  t('explicit', () => box<int>(1));
  t('explicit value', () {
    final x = box<int>;
    return '${x(1)} ${x.runtimeType}';
  });
  t('explicit property', () {
    final x = Box.create<int>;
    return '${x(1)} ${x.runtimeType}';
  });
  t('called', () => '${Box.create(1)} ${Box.create<num>(1)}');
  t('two', () {
    final BI a = box, b = Box.create;
    return [a(1), b(2), identical(a, b), a == b];
  });
  t('argument', () => [1, 2].map<Box<int>>(Box.create).toList());
  t('constant', () {
    const BI x = Box.create;
    return '${identical(x, box<int>)} ${x(3).value}';
  });
}
