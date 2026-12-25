class B<T extends Object> { Type get t => T; }
void main() {
  print(Expando().runtimeType); print(Expando('a').runtimeType); var e = Expando(); print(e.runtimeType);
  Object? o = Expando(); print(o.runtimeType); print(B().t); print(WeakReference(e).runtimeType);
  Expando<int> i = Expando(); print(i.runtimeType);
  print([<double>{-0.0}.first, <num>{-0.0}.first, {-0.0: 1}.keys.first, <double>{0.0, -0.0}.length, ({}..[-0.0] = 1).keys.first, {'a': -0.0}['a']]);
  const double z = -0.0; const s = 'v=$z'; print(s); double y = -0.0; print('v=$y');
  const double w = 9223372036854775808; const r = 'v=$w'; print(r); double x = 9223372036854775808; print('v=$x');
  print([1].runtimeType);
}
