import 'linked.dart';

typedef HiddenAlias = Hidden;

extension type Hidden(Object? data) implements Link {
  factory Hidden.make(Object? x) {
    print('hidden $x');
    return Hidden(x);
  }
}
