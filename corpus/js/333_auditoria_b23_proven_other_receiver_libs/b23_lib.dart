import 'main.dart';

// Implementations of Base in another library.
class ConstImpl implements Base {
  @override
  final List<int> xs = const [7];
}

class Overrider extends Base {
  @override
  List<int> get xs => List.filled(1, 8);
}

class NsmParent {
  @override
  dynamic noSuchMethod(Invocation i) => const [9];
}

class InheritsNsm extends NsmParent implements Base {}

mixin NsmMixin {
  @override
  dynamic noSuchMethod(Invocation i) => List<int>.unmodifiable([10]);
}

class MixesNsm with NsmMixin implements Base {}

enum EnumImpl implements Base {
  only;

  @override
  List<int> get xs => const [11];
}

class Wrapper {
  final Base inner;
  Wrapper(this.inner);
}

List<Base> others() =>
    [ConstImpl(), Overrider(), InheritsNsm(), MixesNsm(), EnumImpl.only];
