extension E<T extends Never> on T {
  f() => foo;
  g() => foo(1);
  h() { foo = 1; }
  i() => this.foo;
}
void main() { print(1); }
