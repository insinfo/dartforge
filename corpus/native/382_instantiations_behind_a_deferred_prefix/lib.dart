T top<T>(T x) => x;
T _hidden<T>(T x) => x;
const hidden = _hidden;
class C {
  static T st<T>(T x) => x;
  static const kept = st;
}
extension E on int {
  static T st<T>(T x) => x;
}
final last = top;
