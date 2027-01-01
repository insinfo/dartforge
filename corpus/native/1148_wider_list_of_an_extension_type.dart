// `x[i] = v` and `x.add(v)` through an extension type that shows a list as one
// of a wider element: the list takes only its own element.
extension type Plain(List<double> xs) implements List<num> {
  void putInt() {
    this[0] = 1;
  }

  void putNum(num v) {
    this[0] = v;
  }
}

extension Outside on Plain {
  void putOutside() {
    this[0] = 1;
  }
}

extension type Bools(List<bool> xs) implements List<Object> {}

extension type Same(List<double> xs) implements List<double> {}

extension type Over(Plain p) implements Plain {}

extension type Bare(Plain p) implements List<num> {}

extension type Generic<T extends num>(List<T> xs) implements List<num> {}

extension type Of<T>(List<T> xs) implements List<Object?> {}

class Animal {}

class Cat extends Animal {}

class Lion extends Cat {}

class Dog extends Animal {}

extension type Cats(List<Cat> xs) implements List<Animal> {
  void putDog() {
    add(Dog());
  }

  void putThis(Animal a) {
    this.add(a);
  }
}

extension type Animals(List<Animal> xs) implements List<Animal> {}

extension type Names<T extends Object>(List<T> xs) implements List<Object> {}

class Holder {
  Plain field;
  final Plain constant;
  static Plain shared = Plain([0.5]);
  Holder(this.field, this.constant);
}

final Plain top = Plain([0.5]);

void check(String name, void Function() f) {
  try {
    f();
    print('$name: written');
  } on TypeError {
    print('$name: caught');
  }
}

void bound<X extends Plain>(X x) => x[0] = 1;
void element<X extends num>(Of<X> x, Object v) => x[0] = v;

Future<int> soon(int v) async => v;

Future<void> later(Plain plain) async {
  try {
    plain[0] = await soon(1);
    print('later: written');
  } on TypeError {
    print('later: caught');
  }
  plain[await soon(0)] = 6.5;
  print(plain.xs);
}

Future<void> main() async {
  final plain = Plain([0.5, 1.5]);
  final bools = Bools([true]);
  final int one = plain.length - 1;
  final num both = one;
  check('literal', () => plain[0] = 1);
  check('int', () => plain[0] = one);
  check('num', () => plain[0] = both);
  check('double', () => plain[0] = 2.5);
  check('double num', () => plain[0] = both + 0.5);
  print(plain.xs);
  check('plus', () => plain[0] += 1);
  check('plus int', () => plain[0] = one + 1);
  check('whole', () => plain[0] ~/= 1);
  check('if null', () => plain[0] ??= 1);
  check('increment', () => plain[0]++);
  check('prefix', () => --plain[0]);
  print('${plain.xs} ${plain[0]++} ${++plain[0]} ${plain.xs}');
  check('cascade', () => plain..[0] = 1);
  check('cascade plus', () => plain..[0] += 1);
  final Plain? maybe = one == 1 ? plain : null;
  check('null aware', () => maybe?[0] = 1);
  check('bang', () => maybe![0] = 1);
  check('this', plain.putInt);
  check('this num', () => plain.putNum(one));
  check('extension', plain.putOutside);
  final holder = Holder(Plain([0.5]), Plain([0.5]));
  check('field', () => holder.field[0] = 1);
  check('final field', () => holder.constant[0] = 1);
  check('field plus', () => holder.field[0] += 1);
  check('static', () => Holder.shared[0] = 1);
  check('top', () => top[0] = 1);
  check('call', () => (() => plain)()[0] = 1);
  check('element', () => [plain][0][0] = 1);
  check('over', () => Over(plain)[0] = 1);
  check('bare', () => Bare(plain)[0] = 1);
  check('generic', () => Generic<double>([0.5])[0] = 1);
  check('generic int', () => Generic<int>([5])[0] = 1);
  final Generic<num> covariant = Generic<double>([0.5]);
  check('generic num', () => covariant[0] = 1);
  check('of', () => Of<double>([0.5])[0] = 1);
  check('of bound', () => element(Of<double>([0.5]), 1));
  check('bound', () => bound(plain));
  check('bools', () => bools[0] = 1);
  check('bools double', () => bools[0] = 0.5);
  check('bools text', () => bools[0] = 'a');
  check('bools right', () => bools[0] = one == 0);
  check('same', () => Same([0.5])[0] = 1);
  final num number = plain[0];
  final Object object = plain[1];
  final Object truth = bools[0];
  num sum = 0;
  for (var i = 0; i < plain.length; i++) {
    sum += plain[i];
  }
  print('$number $object $truth $sum');
  print('${plain.xs} ${bools.xs} ${holder.field.xs} ${holder.constant.xs}');
  await later(plain);
  adds();
}

void adds() {
  final cats = Cats([Cat()]);
  final Animal dog = Dog();
  final Animal lion = Lion();
  check('add', () => cats.add(Dog()));
  check('add animal', () => cats.add(dog));
  check('add lion', () => cats.add(Lion()));
  check('add lion animal', () => cats.add(lion));
  check('add name', cats.putDog);
  check('add this', () => cats.putThis(dog));
  check(
    'add cascade',
    () => cats
      ..add(Cat())
      ..add(dog),
  );
  check('add over', () => Animals([Cat()]).add(dog));
  check('add own list', () => Animals(<Cat>[]).add(dog));
  check('set', () => cats[0] = dog);
  final names = Names<String>(['a']);
  check('add int', () => names.add(1));
  check('add text', () => names.add('b'));
  final numbers = Names<num>([1]);
  check('add num', () => numbers.add(2.5));
  check('add num text', () => numbers.add('x'));
  final lists = Names<List<num>>([]);
  check('add list', () => lists.add(<int>[1]));
  check('add list text', () => lists.add(<String>['a']));
  check('add double', () => Names<double>([0.5]).add(1));
  check('add bool', () => Names<bool>([true]).add(1));
  print([for (final cat in cats.xs) cat is Lion]);
  print('${names.xs} ${numbers.xs} ${lists.xs}');
}
