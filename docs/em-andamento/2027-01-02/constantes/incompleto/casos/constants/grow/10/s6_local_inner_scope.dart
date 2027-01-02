void main() {
  const x = 1;
  const a = <Object>['v$x', <int>[x]];
  {
    const x = 2;
    print([const <Object>[...a], const <Object>[...a, x]]);
    f() {
      const x = 3;
      return const <Object>[...a, x];
    }
    print(f());
  }
}
