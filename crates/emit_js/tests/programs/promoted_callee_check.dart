// What the `call` of a promoted representation gives is checked like what any member
// seen through a supertype gives. `-O3` and `-O4` remove the check: not in the corpus.
class C<T> {
  void Function(T) call() => (T x) {};
}
extension type W(Object _o) {
  void run() {
    if (_o is C<num>) _o();
  }
  void say() {
    if (_o is C<num>) print(_o().runtimeType);
  }
}
void main() {
  W(C<num>()).run();
  try {
    W(C<int>()).run();
    print('no error');
  } on TypeError {
    print('TypeError');
  }
}
