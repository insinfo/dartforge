// Valid forms of the VM's annotation for objects that isolates share.
import 'dart:ffi';
import 'dart:isolate';
import 'dart:typed_data';

const shared = pragma('vm:deeply-immutable');

@shared
sealed class Shape {
  const Shape();
  int get sides;
}

@shared
final class Square extends Shape {
  final double side;
  final String? name;
  static int created = 0;
  static late List<int> log;
  Square(this.side, [this.name]) {
    created++;
  }
  @override
  int get sides => 4;
}

@shared
final class Pair<A extends Shape, B extends int?> implements Shape {
  final A first;
  final B second;
  final Pointer<Void>? address = null;
  final Float32x4 lanes = Float32x4.zero();
  final num total = 1.5;
  final Null nothing = null;
  final Pair<A, B>? next;
  Pair(this.first, this.second, [this.next]);
  @override
  int get sides => 2;
}

@shared
final class Named = Object with Plain;

mixin Plain {
  String get text => 'plain';
}

// Another annotation of the same name is not the pragma.
class Pragma {
  final String name;
  const Pragma(this.name);
}

@Pragma('vm:deeply-immutable')
class Open {
  List<int> values = [1];
}

Future<void> main() async {
  final pair = Pair<Square, int>(Square(2, 'a'), 3, Pair(Square(1), 4));
  print([pair.first.side, pair.first.name, pair.second, pair.next!.second, pair.sides, pair.total]);
  print([Named().text, Open().values, Square.created]);
  final received = await Isolate.run(() => Pair<Square, int>(Square(5), pair.second));
  print([received.first.side, received.second, received.lanes]);
}
