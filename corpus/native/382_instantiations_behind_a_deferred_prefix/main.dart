// Behind a deferred prefix only the tear-off that its context instantiates is a constant;
// parentheses around a tear-off change nothing.
import 'aliases.dart' deferred as a;
import 'aliases.dart' show G, P, Box, Swap;
import 'lib.dart' show top, hidden, C;
import 'lib.dart' deferred as d hide E;

typedef F = int Function(int);
void show(String what, List<(Object, Object)> pairs) => print(
    '$what ${pairs.map((p) => '${identical(p.$1, p.$2)}/${p.$1 == p.$2}').join(' ')}');
F Function() later = () => d.top;
void main() async {
  await a.loadLibrary();
  await d.loadLibrary();
  show('instantiated constructor', [
    ((a.G.named)<int>, G<int>.named),
    ((a.G.named)<int>, (a.G.named)<int>),
    ((a.Box.named)<int>, Box<int>.named),
    ((G.named)<int>, G<int>.named)
  ]);
  G<int> Function() g = (a.G.named);
  Box<int> Function(int) b = ((a.Box.named));
  show('implicit constructor', [(g, G<int>.named), (b, Box<int>.named)]);
  F p1 = (d.top), p2 = ((d.C.st)), p3 = (d.hidden), p4 = ((d.C.kept));
  show('parentheses', [
    (p1, top<int>),
    (p2, C.st<int>),
    (p3, hidden<int>),
    (p4, C.kept<int>),
    (((d.top))<int>, top<int>),
    ((d.top)<int>, (d.top)<int>),
    (later(), top<int>)
  ]);
  show('hash', [
    (d.top<int>.hashCode, top<int>.hashCode),
    (p3.hashCode, hidden<int>.hashCode)
  ]);
  print({d.top<int>, top<int>, p3, hidden<int>}.length);
}
