class R {
  final Object? n;
  const R(bool again) : n = again ? const R(false) : null;
}
Never never() => throw 0;
const yes = true;
const r = R(true);
void main() {
  if (1 case == (yes ? 1 : never())) print(r.n != null);
  if ({1: 2} case {(yes ? 1 : never()): 2}) print('key');
}
