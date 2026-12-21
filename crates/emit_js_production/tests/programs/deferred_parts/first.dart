import 'common.dart';
import 'main.dart' show shared;

int _counter = 0;

String greet(String who) => '${tag('first')} hello $who, only-in-part-first';

List<int> constant() => const [1, 2, 3];

int count() => ++_counter + shared.length;

class Child extends Base {
  Child(super.value);
  @override
  String name() => 'Child';
  @override
  int factor() => 10;
}
