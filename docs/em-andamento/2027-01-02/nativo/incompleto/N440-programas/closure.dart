T id<T>(T x) => x;
typedef Take = int Function(int Function(int));
int take(int Function(int) f) => f(42);
extension E<S extends Take> on S { Object? run() => (() => [call].first(id))(); }
void main() => print(E<Take>(take).run());
