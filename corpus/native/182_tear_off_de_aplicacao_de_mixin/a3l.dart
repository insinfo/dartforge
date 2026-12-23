class LA {
  final int a;
  final List<String> log;
  LA(this.a, {String s = 'd'}) : log = [s];
  LA._priv()
      : a = -1,
        log = [];
}

mixin LM {
  int extra = 9;
  String who() => 'LM ${runtimeType} $extra';
}
class LB = LA with LM;
typedef AL = LB;

abstract class LAbs {
  int get z => 4;
}

class LImpl = LAbs with LM;
