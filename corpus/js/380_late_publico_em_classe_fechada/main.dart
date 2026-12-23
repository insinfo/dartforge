// A trusted public `late` field (`@pragma('dart2js:late:trust')`) of a class
// nothing outside its library can extend or implement (a private or `final`
// class) is a plain property in production when the whole program shows it
// non-virtual (`DARTFORGE_JSPROD_LATE_PUBLIC`). Reads and writes by name,
// through `dynamic`, from another library, by a formal `this.x`, by the
// initializer list and through `super`, a nullable field holding `null`, and
// the classes that keep the accessors (overridden, implemented, covariant,
// not trusted) give the same output.
import 'l380_lib.dart';

class View {
  final _ViewData d;
  int id = 0;
  View(this.d) {
    d.view = this;
  }
}

final class _ViewData {
  @pragma('dart2js:noInline')
  _ViewData(this.flags);

  @pragma('dart2js:late:trust')
  late final View view;

  int flags;
}

// Trusted at the class.
@pragma('dart2js:late:trust')
class _Counter {
  late int value;
  late final String name;
  _Counter.named(this.name);
  _Counter.init() : value = 5, name = 'i';
}

// Not overridden: `super.value` reads and writes the same property.
class _Counter2 extends _Counter {
  _Counter2() : super.init();
  int bump() {
    super.value = super.value + 1;
    return super.value;
  }
}

// Nullable: `null` is a value, `??=` sees it.
final class _Opt {
  @pragma('dart2js:late:trust')
  late int? n;
}

// Overridden in the library: keeps its accessors.
@pragma('dart2js:late:trust')
class _Base {
  late int x;
}

class _Sub extends _Base {
  int writes = 0;
  @override
  int get x => super.x * 10;
  @override
  set x(int v) {
    writes++;
    super.x = v;
  }
}

// Implemented in the library: the implementer has its own `y`.
final class _Impl {
  @pragma('dart2js:late:trust')
  late int y;
}

final class _Fake implements _Impl {
  @override
  int y = 77;
}

// Covariant: keeps the checked setter.
final class _Box<T> {
  @pragma('dart2js:late:trust')
  late T item;
}

// Not trusted: the `LateError` stays.
final class _Plain {
  late int z;
  late final int w;
}

String kind(Object e) => e is TypeError
    ? 'TypeError'
    : '$e'.contains('LateInitialization')
        ? 'LateError'
        : 'other';

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return kind(e);
  }
}

void main() {
  final views = [for (var i = 0; i < 3; i++) View(_ViewData(i))..id = i * 2];
  print(views.map((v) => '${v.d.view.id}/${v.d.flags}').join(' '));
  dynamic dd = views[1].d;
  print('dinamico: ${dd.view.id}');

  final c = _Counter.named('n');
  c.value = 1;
  c.value += 2;
  c.value++;
  print('classe confiada: ${c.value} ${c.name}');
  dynamic dc = c;
  dc.value = 10;
  print('dinamico escrita: ${c.value} ${dc.name}');
  dc.value += 5;
  dc.value++;
  final c2 = _Counter2()..value = 7;
  print('super: ${c2.bump()} ${c2.value} ${_Counter.init().value}');
  final o = _Opt()..n = null;
  o.n ??= 3;
  final o2 = _Opt()..n = 1;
  o2.n ??= 4;
  o2.n = null;
  print('anulavel: ${o.n} ${o2.n} ${c.value}');

  final s = _Sub();
  s.x = 4;
  _Base b = s;
  print('sobrescrito: ${s.x} ${b.x} ${s.writes}');

  _Impl i = _Fake();
  print('implementado: ${i.y}');
  final real = _Impl();
  real.y = 5;
  print('real: ${real.y}');

  _Box<Object> box = _Box<int>();
  print('covariante: ${t(() => box.item = 's')} ${t(() => box.item = 3)} ${box.item}');

  final p = _Plain();
  print('nao confiado: ${t(() => p.z)} ${t(() => p.w)}');
  p.w = 1;
  print('nao confiado segunda: ${t(() => p.w = 2)} ${p.w}');

  final h = Holder.named('h');
  h.count = 3;
  print('outra biblioteca: ${describe(h)} ${h.label}');
  dynamic dh = Holder();
  dh.label = 'x';
  dh.count = 9;
  print('outra biblioteca dinamico: ${describe(dh)}');
}
