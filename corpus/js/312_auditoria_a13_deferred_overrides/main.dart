// Regression: the only overrides of Base's trivial getter/setter/empty
// method and of its late field live in a DEFERRED library. The closed world
// must still see them, before and after loadLibrary.

import 'a13_base.dart';
import 'a13_deferred.dart' deferred as d;

void main() {
  print(use(Base(4)));
  d.loadLibrary().then((_) {
    print(use(d.makeLate()));
    print(use(d.makeImpl()));
    print(log.join(','));
  });
}
