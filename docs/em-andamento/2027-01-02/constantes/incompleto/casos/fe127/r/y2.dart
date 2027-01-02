extension on String {
  int operator <(int f) => 1;
  Object operator >(String f) => true;
}
void t(Object? Function() f) { try { print(f()); } catch (e) { print(e is TypeError); } }
void main() {
  t(() => switch ('a') { < 1 => 1, _ => 2 });
  t(() => switch ('a') { > 'a' => 1, _ => 2 });
  t(() => switch ('a') { > 1 => 1, _ => 2 });
}
