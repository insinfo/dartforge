// @dart=2.15
T id<T>(T x) => x;
Future<int Function(int)> f() async { return id; }
void main() async { print((await f())(1)); }
