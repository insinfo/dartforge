T id<T>(T x) => x;
typedef Take = int Function(int Function(int));
int take(int Function(int) f) => f(42);
extension E<S extends Function> on S { Object? run() { final g = call; return [g((int x) => x), [g] is List<S>]; } Object? two() => call((int x) => x); }
void main() => print([E<Take>(take).run(), E<Take>(take).two()]);
