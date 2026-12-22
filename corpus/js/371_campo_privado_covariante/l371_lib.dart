import 'main.dart';

// Another library's class that implements `G`: it cannot have `G`'s private
// members, so a write of `_w` through `G` finds no setter.
class Outra<T> implements G<T> {
  @override
  dynamic noSuchMethod(Invocation i) => 'nsm';
}
