// erro-de-compilacao
// The private constructors of another library cannot be torn off (JS66).
import 'other.dart' as o;

void main() {
  print(o.Parent._hidden);
  print(o.Mixed._hidden);
}
