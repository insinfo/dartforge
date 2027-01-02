T id<T>(T x) => x;
typedef Take = int Function(int Function(int));
int take(int Function(int) f) => f(42);
extension E<S extends Take> on S { Object? run() { final g = this.call; return g(id) + this.call(id) + this(id); } }
void main() => print(E<Take>(take).run());
