const dynamic no = false;
const e = <int>[if ((no)) 1];
void main() {
  switch (<int>[]) {
    case const <int>[...e]:
      print('a');
    default:
      print('b');
  }
  print(identical(const <int>[...e], const <int>[]));
}
