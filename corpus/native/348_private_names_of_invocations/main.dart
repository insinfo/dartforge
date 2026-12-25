// The name an `Invocation` gives of a private member is that of its library:
// equal to the literal of the library that called or declared the member, and to
// no other. The one of a setter is no literal's.
import 'other.dart';

class Recorder {
  static final seen = <Symbol>[];

  @override
  dynamic noSuchMethod(Invocation call) {
    final name = call.memberName, named = call.namedArguments;
    seen.add(name);
    print([
      name,
      name == #_m,
      name == #_g,
      name == otherM,
      name == Symbol('_g='),
      name == Symbol('_m')
    ]);
    print([
      call.isSetter,
      named,
      named.keys.map((k) => [k == #_n, k == Symbol('_n')]).toList()
    ]);
    return call.isGetter ? 0 : null;
  }
}

class Interface {
  void _m(int x, {int? n}) {}
  int _g = 0;
}

class Forwarder extends Recorder implements Interface {}

class OtherForwarder extends Recorder implements OtherBase {}

class Plain {}

class Own {
  void _m(int x) {}
  T _t<T>(T x) => x;
}

class RecordingOwn extends Recorder {
  void _m(int x) {}
  T _t<T>(T x) => x;
}

void attempt(void Function() f) {
  try {
    f();
  } catch (e) {
    print(e);
  }
}

void main() {
  dynamic r = Recorder();
  r._m(1, _n: 2);
  r._g;
  r._g = 1;
  r._m = 3;
  other(r);
  print('forwarders');
  final f = Forwarder();
  f._m(1);
  f._m(1, n: 2);
  f._g;
  f._g = 1;
  other(f);
  dynamic d = f;
  d._m(1, n: 5);
  d._g = 3;
  d._m(1, 2, 3);
  d._m(1, x: 3);
  dynamic o = OtherForwarder();
  other(o);
  o._m(1);
  o._g;
  o._g = 1;
  print('arguments');
  dynamic own = RecordingOwn();
  own._m();
  own._m<int>(1);
  own._t<int, int>(1);
  final seen = Recorder.seen;
  print(seen.map(seen.indexOf).toList());
  print(seen.map((s) => s.hashCode == seen.firstWhere((x) => x == s).hashCode).toSet());
  print('errors');
  dynamic p = Plain(), n, own_ = Own();
  attempt(() => p._m(1, _n: 2));
  attempt(() => p._g);
  attempt(() => p._g = 1);
  attempt(() => other(p));
  attempt(() => n._m(1));
  attempt(() => n._g);
  attempt(() => n._g = 2);
  attempt(() => own_._m());
  attempt(() => own_._t<int, int>(1));
}
