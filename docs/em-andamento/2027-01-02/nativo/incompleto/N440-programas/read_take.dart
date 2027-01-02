T id<T>(T x) => x;
typedef Take = int Function(int Function(int));
int take(int Function(int) f) => f(42);
extension E on Take { Object? run() { final g = call; return g(id); } }
void main() => print(E(take).run());
