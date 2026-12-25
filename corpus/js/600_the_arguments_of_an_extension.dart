// Preserves inferred arguments of nominal and function receivers, including a
// phantom parameter and a contravariant parameter constraint. Explicit
// applications widen the receiver for reads, writes, tear-offs, calls and
// operators. The nested application has a different instantiation.
extension type Box<T>(int id) {}

extension Read<T> on Box<T> {
  Type get type => T;
  Type method() => T;
  Type operator [](int index) => T;
  Type operator +(Object? value) => T;
  Type operator ~() => T;
  Type call() => T;
  set write(Object? value) => print(T);
  void operator []=(int index, Object? value) => print(T);
}

extension FunctionType<T> on T Function(T) {
  Type get argument => T;
}

int narrow(num x) => 1;

void main() {
  final box = Box<int>(1);
  print(box.type);
  print(Read<num>(box).type);
  print(Read<num>(box).method());
  print(Read<Object>(box).method());
  final method = Read<Object>(box).method;
  print(method());
  print(Read<num>(box)[1]);
  print(Read<num>(box) + Read<int>(box).method());
  print(~Read<num>(box));
  print(Read<num>(box)());
  Read<num>(box).write = box.type;
  Read<num>(box)[0] = box.type;
  print(narrow.argument);
}
