// Regression for the closed-world queries across libraries: every override
// of a member of `Base` lives here, in another library. If `single_target`,
// `stable_field` or `non_virtual_field` missed a declarer of another library,
// the methods of a07_lib.dart would read Base's storage instead of these.

import 'a07_lib.dart';

int counter = 0;
final List<String> log = <String>[];

class Sub extends Base {
  Sub() : super(1, State(10), 100, 's');
  @override
  int get id => 1000 + counter++; // getter overriding a final field
  @override
  final State st = State(20); // field overriding a final field
  // A private name of THIS library: not an override of Base._priv.
  int get _priv => -1;
  @override
  late final int lateInit = 5; // late field overriding a late field
  @override
  void hook() => log.add('Sub.hook');
}

class Impl implements Base {
  @override
  int get id => 7;
  @override
  State get st => State(30 + counter++); // fresh object each read
  @override
  String get tag => 'impl';
  @override
  int get lateInit => 8;
  @override
  int lateNoInit = 4;
  @override
  int get flags => -5;
  @override
  set flags(int f) => log.add('Impl.flags=$f');
  @override
  bool get odd => true;
  @override
  int get priv => 9;
  @override
  void hook() => log.add('Impl.hook');
  @override
  String report() => 'Impl.report';
  @override
  String readLate() => 'Impl.readLate';
  // `Base._priv` is a private member of another library: not implementable.
}

class Nsm extends Base {
  Nsm() : super(2, State(40), 200, 'n');
  @override
  dynamic noSuchMethod(Invocation i) => 'nsm';
}

class WithMx extends Base with Mx {
  WithMx() : super(3, State(50), 300, 'm');
}

void main() {
  final all = <Base>[Base(4, State(60), 400, 'b'), Sub(), Impl(), Nsm(), WithMx()];
  for (final b in all) {
    print(b.report());
    print(b.readLate());
    try {
      print(external(b));
    } on NoSuchMethodError {
      print('external: NoSuchMethodError');
    } on Error {
      print('external: Error');
    }
    print(setFlags(b, 77));
    print(callHook(b));
  }
  final base = Base(5, State(1), 2, 't');
  base.lateNoInit = 6;
  print(base.readLate());
  print(WithMx().fromMixin());
  print(log.join(','));
  print('counter=$counter');
}
