// @dart=2.14
T id<T>(T x) => x;
void main() { var f = id<int>; print(f(1)); }
