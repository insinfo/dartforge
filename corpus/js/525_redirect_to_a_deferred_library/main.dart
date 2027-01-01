// sdk-wrong: UP23, language specification, "Redirecting Factory Constructors": a factory that redirects through a deferred prefix names a type of a library that is not loaded yet, so creating the object before `loadLibrary()` completes is an error (`tests/language/deferred/redirecting_factory_test.dart`). The VM, dart2js and DDC 3.6.2 and 3.14.5 redirect without the check.
// A factory that redirects to a constructor of a deferred library checks, when
// it is called, that the library is loaded: directly, through another
// redirecting factory, as a tear-off, with the arguments already evaluated.
import 'classes.dart';
import 'late.dart' deferred as late_;

class Named extends Base {
  Named(super.text);
  Named.other(super.text);
  factory Named.far(String text) = late_.Far;
  factory Named.near(String text) = Named.other;
  factory Named.throughNear(String text) = Named.far;
  factory Named.farNamed(String text, {int count}) = late_.Far.counted;
  factory Named.farFactory(String text) = late_.Far.made;
}

class Box<T> {
  final T value;
  Box(this.value);
  factory Box.far(T value) = late_.FarBox<T>;
}

String argument(String text) {
  print('argument $text');
  return text;
}

void attempt(String name, Object Function() create) {
  try {
    print('$name: ${create()}');
  } catch (e) {
    print('$name: not loaded, ${e is Error}');
  }
}

void all() {
  attempt('far', () => Named.far(argument('a')));
  attempt('near', () => Named.near('b'));
  attempt('throughNear', () => Named.throughNear('c'));
  attempt('farNamed', () => Named.farNamed('d', count: 2));
  attempt('farNamed without count', () => Named.farNamed('e'));
  attempt('farFactory', () => Named.farFactory('f'));
  attempt('tear-off', () => [for (var f in [Named.far, Named.near]) f('g')]);
  attempt('box', () => Box<int>.far(3).runtimeType);
  attempt('prefix', () => late_.Far('h'));
}

void main() async {
  all();
  await late_.loadLibrary();
  print('loaded');
  all();
}
