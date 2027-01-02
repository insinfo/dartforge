// @dart=2.14
T f<T>(T x) => x; void main() { print((f)<int>(1)); var g = f; g<int>(1); }
