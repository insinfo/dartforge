List<Object> f<T>() {
  const a = <Object>[1];
  const b = a;
  return const <Object>[...b];
}
void main() {
  print(identical(f<int>(), f<String>()));
  print(identical(f<int>(), const <Object>[1]));
}
