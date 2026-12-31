import 'package:pk/l.dart' as a;
import '../lib/l.dart' as b;
import '../lib/k.dart' as k;
import 'package:pk/k.dart' as kp;
void main() {
  a.n++;
  print([a.t() == b.t(), b.n, k.read(), kp.read(), k.u() == b.t(), kp.u() == a.t(), (a.C() as Object) is b.C]);
  print([a.C, b.C]);
}
