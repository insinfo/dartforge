// The tear-off of a constructor that a mixin application forwards checks the
// arguments of a dynamic call against the parameters as the application sees
// them.
class Parent<T> {
  final T value;
  Parent(this.value, [int n = 7]);
  Parent.list(List<T> values, {T? other}) : value = other ?? values.first;
}

mixin M {}

class Closed = Parent<String> with M;
class Open<T> = Parent<T> with M;
class Again = Closed with M;
class OpenAgain<T> = Open<List<T>> with M;

void check(String what, Object? Function() f) {
  try {
    print('$what: ${f().runtimeType}');
  } on TypeError {
    print('$what: TypeError');
  }
}

void main() {
  final dynamic closed = Closed.new;
  check('closed', () => closed('s'));
  check('closed, wrong', () => closed(1));
  check('closed, wrong optional', () => closed('s', 's'));
  const dynamic again = Again.list;
  check('again', () => again(['s'], other: 'o'));
  check('again, wrong', () => again([1]));
  check('again, wrong named', () => again(['s'], other: 1));
  final dynamic open = Open<int>.new;
  check('open', () => open(1));
  check('open, wrong', () => open('s'));
  final dynamic openAgain = OpenAgain<int>.new;
  check('open again', () => openAgain([1]));
  check('open again, wrong', () => openAgain(['s']));
  final dynamic generic = Open.new;
  check('generic', () => generic<int>(1));
  check('generic, wrong', () => generic<int>('s'));
  check('covariant', () {
    final Parent<Object> Function(int) f = Open<int>.new;
    return (f as dynamic)('s');
  });
}
