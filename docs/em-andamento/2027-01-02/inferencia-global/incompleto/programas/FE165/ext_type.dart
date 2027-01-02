extension type E(int Function(int) f) implements Function {
  Object? run() => call(3);
  Object? run2() => this.call(3);
}
void main() { print(E((x) => -x).run()); print(E((x) => -x).run2()); }
