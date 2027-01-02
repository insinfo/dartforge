T larger<T extends num>(T a, T b) => a > b ? a : b;
T same<T>(T x) => x;
class Plain { const Plain(this.run); final int Function(int, int) run; }
const a = Plain(larger), b = Plain(larger<int>);
class G<T> { const G(this.change, this.value); final T Function(T)? change; final T value; }
const g = G('x'.length == 1 ? same : same, 'x');
void main() { print(identical(a.run, b.run)); print(identical(a, b)); print(g is G<String>); print(g is G<dynamic>); }
