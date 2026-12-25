// Constant constructors above an alias, named and positional, through several classes.
class Base {
  final Object? a, b;
  const Base([this.a = 'x', this.b = 7]);
  const Base.named({this.a = 'n', this.b = const [1, 2]});
}

mixin Greets {
  String greet() => 'hello';
}

class Applied = Base with Greets;

class Over extends Applied {
  const Over([super.a, super.b]);
  const Over.named({super.a, super.b}) : super.named();
}

class Deep extends Over {
  const Deep([super.a, super.b]);
  const Deep.narrow([String? super.a, String? super.b]);
  const Deep.named({super.b, int? super.a}) : super.named();
}

T id<T>(T x) => x;

void main() {
  print(identical(const Over(), const Over('x', 7)));
  print(identical(const Over(), const Over('x')));
  print(identical(const Over.named(), const Over.named(a: 'n', b: [1, 2])));
  print(identical(const Deep(), const Deep('x', 7)));
  print(identical(const Deep.narrow(), const Deep.narrow('x', null)));
  print(identical(const Deep.named(), const Deep.named(a: null, b: [1, 2])));
  for (final x in [
    const Over(),
    id(Over) == Over ? Over() : null,
    const Over.named(),
    Over.named(),
    const Deep(),
    Deep(),
    const Deep.narrow(),
    Deep.narrow(),
    const Deep.named(),
    Deep.named(),
    Deep.new(),
    (Deep.narrow)(),
    Function.apply(Deep.named, []),
  ]) {
    print('${x.a} ${x.b} ${x.greet()}');
  }
}
