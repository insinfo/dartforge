// @dart=2.15
T id<T>(T x) => x;
void main() { final l = <T Function<T>(T)>[id]; for (int Function(int) f in l) { print(f(1)); } }
