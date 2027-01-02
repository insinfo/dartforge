// @dart=2.15
T id<T>(T x) => x;
void main() { var g = id; final l = <int Function(int)>[id, g]; print(l[1](1)); }
