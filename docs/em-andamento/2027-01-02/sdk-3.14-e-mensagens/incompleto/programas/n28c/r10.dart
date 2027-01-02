// @dart=2.14
T f<T>(T x) => x; void main() { print((f)<int>); print(f<int>(1)); print((f)<int>(1)); }
