// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// Checks raw extension types in object patterns. The omitted arguments come
// from the matched type (`downwardInferObjectPatternRequiredType`); here they
// are `dynamic`, or the bound, because the raw pattern type is also the context
// of the initializer, so `Box(1)` is a `Box<dynamic>`. Also checks explicit
// widening and the inferred type of a list literal containing the extracted
// representation.
extension type Box<T>(T value) {
  Type get type => T;
}
extension type Bounded<T extends num>(T value) {
  Type get type => T;
}
void main() {
  var Box(:value, :type) = Box(1);
  print(type);
  print([value].runtimeType);
  var Box<num>(value: v, type: t) = Box(1);
  print(t);
  print([v].runtimeType);
  var Bounded(type: bound) = Bounded(1);
  print(bound);
}
