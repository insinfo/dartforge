// Libraries in files whose names have only letters, as the compiler's own
// families of symbols have: their functions are functions of the program.
import 'rti';
import 'mt' as other;

Object? sink;

void main() {
  final unused = [1];
  ping();
  step(1);
  try {
    sink = [step(1), step(2), step(3)];
  } catch (e) {
    print('caught $e');
  }
  print(other.greeting('you'));
  for (final a in <dynamic>[Account(3), other.Account()]) {
    print(a.next);
  }
}
