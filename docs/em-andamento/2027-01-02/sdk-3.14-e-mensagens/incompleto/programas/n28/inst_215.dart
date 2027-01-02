// @dart=2.15
T id<T>(T x) => x;
void main() { var f = id<int>; print(f(1)); }
