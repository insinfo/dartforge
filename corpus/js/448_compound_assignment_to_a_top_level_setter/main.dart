// A compound assignment to a top-level setter reads the getter of the same
// name, with its type, even when each comes from its own library (JS40).
import 'getters.dart' hide shared;
import 'getters.dart' as both;
import 'getters.dart' as g;
import 'reexported.dart';
import 'reexported.dart' as r;
import 'setters.dart' hide shared;
import 'setters.dart' as both;
import 'setters.dart' as s;

part 'part.dart';

int _pair = 1;
int get pair => _pair;
set pair(int v) {
  print('pair $v');
  _pair = v;
}

int? _maybe;
int? get maybe => _maybe;
set maybe(int? v) {
  print('maybe $v');
  _maybe = v;
}

// The setter takes more than the getter gives.
int _narrow = 2;
int get narrow => _narrow;
set narrow(num v) {
  print('narrow $v');
  _narrow = v.toInt();
}

Object? _loose = 5;
int get loose => _loose is int ? _loose as int : -1;
set loose(Object? v) => _loose = v;

int? _some;
int get some => _some ?? 0;
set some(int? v) {
  print('some $v');
  _some = v;
}

String _text = 'a';
String get text => _text;
set text(String v) => _text = v;

bool _flag = false;
bool get flag => _flag;
set flag(bool v) => _flag = v;

class Vector {
  const Vector(this.x);
  final int x;

  Vector operator +(Vector other) => Vector(x + other.x);
  Vector operator -(int by) => Vector(x - by);
  int operator [](int i) => x + i;
  void operator []=(int i, int v) => print('Vector[$i] = $v');
  @override
  String toString() => 'V$x';
}

Vector _place = const Vector(1);
Vector get place => _place;
set place(Vector v) => _place = v;

dynamic _any = 1;
dynamic get any => _any;
set any(dynamic v) => _any = v;

extension OnInt on int {
  static int _held = 60;
  static int get held => _held;
  static set held(int v) {
    print('held $v');
    _held = v;
  }

  static void inside() {
    held += 2;
    held--;
    print(held++);
    print(--held);
    narrow -= 1;
  }

  int through() {
    held *= 2;
    return held;
  }
}

extension type Id(int i) {
  static int _last = 90;
  static int get last => _last;
  static set last(int v) {
    print('last $v');
    _last = v;
  }

  int next() => ++last + i;
}

class Counter {
  static int _count = 10;
  static int get count => _count;
  static set count(int v) {
    print('count $v');
    _count = v;
  }

  static int get narrowed => 4;
  static set narrowed(num v) => print('narrowed $v');

  void run() {
    count += 1;
    count--;
    print(count++);
    pair *= 2;
  }
}

void main() {
  pair += 3;
  pair++;
  print(pair--);
  print(--pair);
  pair <<= 2;
  pair ~/= 3;
  pair |= 8;
  print(pair);
  Counter().run();
  Counter.count -= 5;
  print(Counter.count++);
  print(--Counter.count);
  Counter.narrowed += 1.5;
  print(Counter.narrowed--);
  text += 'b';
  text += '$pair';
  print(text);
  flag |= true;
  flag ^= false;
  print(flag);
  place += const Vector(4);
  place -= 2;
  place--;
  place[3] += 1;
  print(place);
  any += 2;
  any = 'x';
  any += 'y';
  print(any);
  maybe ??= 4;
  maybe = maybe! + 1;
  print(maybe ??= 9);

  OnInt.inside();
  OnInt.held += 4;
  print(OnInt.held--);
  print(1.through());
  Id.last += 5;
  print(Id.last++);
  print(Id(1).next());
  narrow += 1.5;
  print(narrow++);
  print(--narrow);
  loose += 1;
  print(loose++);
  print(loose);
  some += 4;
  print(some--);
  fromPart();
  inPart += 5;
  print(inPart--);

  shared += 1;
  shared--;
  print(shared++);
  r.shared *= 2;
  print(--r.shared);
  both.shared += 3;
  split += 3;
  split++;
  print(split--);
  print(++split);
  once += 1;
  wide *= 2;
  absent ??= 6;
  whole += 2;
  print(whole--);
  s.whole += 2;
  print(s.whole++);
  both.split += 7;
  print(both.split++);
  both.once -= 1;
  both.absent ??= 8;
  bump();
  split -= 1;
  print(g.split);
}
