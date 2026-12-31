// Behind a deferred prefix only the tear-off that its context instantiates is a constant:
// `p.f<int>` and a constant variable of the library are instantiated on each read.
import 'aliases.dart' deferred as a;
import 'aliases.dart' show G, P, Box, Swap;
import 'lib.dart' show top, hidden, C;
import 'lib.dart' deferred as d hide E;

typedef F = int Function(int);

void show(String what, List<(Object, Object)> pairs) =>
    print('$what ${pairs.map((p) => '${identical(p.$1, p.$2)}/${p.$1 == p.$2}').join(' ')}');

void main() async {
  const F l1 = top, l2 = C.st;
  await d.loadLibrary();
  F implicit = d.top;
  show('deferred', [(d.top<int>, d.top<int>), (d.top<int>, l1), (d.C.st<int>, l2), (implicit, l1), (d.C.kept<int>, l2), (d.hidden<int>, d.hidden<int>)]);
  const F l3 = hidden;
  F i1 = d.hidden, i2 = d.C.kept, i3 = d.C.st, i4 = (d.top), i5 = d.last;
  show('implicit', [(i1, l3), (i2, l2), (i3, l2), (i4, l1), (i5, l1), (d.hidden<int>, l3), ((d.top)<int>, l1), ((d.C.st)<int>, l2), (d.last<int>, l1)]);
  const g1 = top, g2 = hidden;
  show('generic', [(d.top, g1), (d.hidden, g2), (d.C.st, C.st), (d.C.kept, d.C.kept), (d.last, d.last)]);
  F pick(bool b) => b ? d.top : d.C.st;
  show('chosen', [(pick(true), l1), (pick(false), l2)]);
  await a.loadLibrary();
  constructors();
}

void constructors() {
  G<int> Function() f = a.G.named, g = a.G.named, h = a.G.make, i = a.G.other, j = a.Same.named;
  print('${identical(a.G.named, a.G.named)} ${identical(f, g)} ${identical(f, G<int>.named)}');
  print('${identical(h, G<int>.make)} ${identical(i, G<int>.other)} ${identical(j, G<int>.named)}');
  G<int> Function() k = (a.G.named), l = ((a.Same.named));
  print('${identical(k, f)} ${identical(l, k)} ${identical(k, G<int>.named)}');
  P<int, String> Function() swapped = a.Swap.named, same = a.P.named;
  print('${identical(swapped, P<int, String>.named)} ${identical(same, P<int, String>.named)} ${identical(swapped, Swap<String, int>.named)}');
  Box<int> Function(int) x = a.Box.named;
  print('${identical(x, Box<int>.named)} ${identical(a.Swap.named, Swap.named)} ${identical(a.Box.named, Box.named)}');
}
