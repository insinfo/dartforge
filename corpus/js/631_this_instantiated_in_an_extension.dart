// `this` in an extension of a generic function type is instantiated by the
// context like any other expression. The analyzer of the Dart SDK refuses it
// (return_of_invalid_type, UP61); the VM and dart2js compile it.
X top<X>(X x) => x;

typedef OnInt = int Function(int);
typedef Same = X Function<X>(X);

extension on Same {
  OnInt get getter => this;
  OnInt method() => this;
  OnInt inParentheses() => (this);
  OnInt block() {
    final OnInt f = this;
    return f;
  }

  Same get unchanged => this;
  Future<OnInt> inAsync() async => this;
  OnInt passed() => pass(this);
  bool equal() {
    final OnInt f = this;
    return f == this<int>;
  }
}

OnInt pass(OnInt f) => f;

void show(String name, Object f) => print('$name ${f is OnInt} ${f is Same}');

void main() async {
  const Same constant = top;
  show('getter', constant.getter);
  show('method', constant.method());
  show('in parentheses', constant.inParentheses());
  show('block', constant.block());
  show('unchanged', constant.unchanged);
  show('async', await constant.inAsync());
  show('passed', constant.passed());
  print(constant.equal());
  print(constant.method()(1));
}
