// A `Type` and the tear-off of a static function with type arguments are constants: what
// a message brings is the object that the isolate has, or becomes it.
import 'dart:isolate';

T same<T>(T x) => x;
T other<T>(T x) => x;

class G<T> {
  G();
  G.named(this.x);
  T? x;
  static U make<U>(U x) => x;
  U member<U>(U x) => x;
}

List<Object> values() => [int, G<List<int>>, same<int>, G.make<String>, G<int>.new, G<double>.named, same, G.make, G<Map<String, int>>];

List<bool> compare(List<Object> a, List<Object> b) => [for (var i = 0; i < a.length; i++) identical(a[i], b[i])];

Future<void> main() async {
  final here = values();
  final port = ReceivePort();
  port.sendPort.send(here);
  print(compare(await port.first as List<Object>, here));
  // The isolate makes its own first, or after.
  print(await Isolate.run(() {
    final own = values();
    return compare(own, here);
  }));
  print(await Isolate.run(() => compare(here, values())));
  print(compare(await Isolate.run(values), here));
  // Twice in a message, in a cycle, and as a key.
  final l = <Object>[same<int>, same<int>];
  l.add(l);
  final map = Map<Object, int>.identity()..[same<int>] = 1..[G<int>] = 2..[G<int>.new] = 3;
  print(await Isolate.run(() => [identical(l[0], l[1]), identical((l[2] as List)[0], same<int>), map[same<int>], map[G<int>], map[G<int>.new], (l[0] as int Function(int))(5)]));
  // Others with the same form are not.
  final object = G<int>();
  final member = object.member<int>;
  print(await Isolate.run(() => [identical(member, object.member<int>), member == object.member<int>, identical(same<int>, other<int>), identical(same<int>, same<num>), member(4)]));
}
