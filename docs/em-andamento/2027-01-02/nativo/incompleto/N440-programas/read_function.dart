T id<T>(T x) => x;
typedef Take = int Function(int Function(int));
int take(int Function(int) f) => f(42);
extension E on Function { Object? run() { final g = call; return g((int x) => x); } Object? two() => call((int x) => x); }
void main() => print([E(take).run(), E(take).two()]);
