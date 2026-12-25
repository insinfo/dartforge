// An unqualified tear-off inside an extension retains its explicit type
// argument even when the receiver type does not mention it. One method is torn
// off with different explicit owner arguments. A call through each closure
// supplies its own method argument. A closure returned from a generic function
// retains the owner argument after the creating frame has returned. The last
// call uses an explicitly instantiated tear-off.
extension Types<T extends Object> on List<T> {
  String member<U extends T>(U value) => '$T/$U/$value';
}

String Function<U extends X>(U) capture<X extends Object>(List<X> source) =>
    Types<X>(source).member;

extension Phantom<T> on int {
  Type type() => T;
  Type Function() captureMember() => type;
}

void main() {
  final lexical = Phantom<String>(0).captureMember();
  print(lexical());
  final wide = Types<num>(<int>[]).member;
  final narrow = Types<int>(<int>[]).member;
  print(wide<double>(1.5));
  print(narrow<int>(2));
  print(wide<int>(3));
  final outer = capture<num>(<int>[]);
  print(outer<double>(2.5));
  final fixed = outer<int>;
  print(fixed(4));
}
