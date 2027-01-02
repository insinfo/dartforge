void main() {
  const x = 1;
  const a = <Object>[x, 'x$x'];
  const b = a;
  {
    const x = 2;
    const a = 'other';
    print([const <Object>[...b], const <Object>[...b, x, a]]);
    print(identical(const <Object>[...b], const <Object>[1, 'x1']));
  }
}
