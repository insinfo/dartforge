// @dart=3.14
import 'e.dart' deferred as p;
const a = p.A(1);
const f = p.A.new;
const g = p.E.new;
void main() async { await p.loadLibrary(); print('$a $f $g'); }
