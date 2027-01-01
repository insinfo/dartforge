// @dart=3.14
import 'e.dart' as p;
const a = p.A(1);
const f = p.A.new;
const g = p.E.new;
void main() => print('$a ${f(2)} ${g(3)}');
