// A parameter, a local or a member hides the import prefix, the class, the alias or
// the extension of the same name: `p.C.name` and `C.name` are then calls on an object.
import 'lib.dart' as p;
import 'lib.dart';

class W {
  void ofPrefix(int x) => print('ofPrefix $x');
  void ofField(int x) => print('ofField $x');
  void ofClass(int x) => print('ofClass $x');
  void ofStatic(int x) => print('ofStatic $x');
  void ofExtension(int x) => print('ofExtension $x');
  void ofLocal(int x) => print('ofLocal $x');
  void ofAlias(int x) => print('ofAlias $x');
  void torn(int x) => print('torn $x');
  String twin(int x, {String y = 'd'}) => 'instance $x $y';
  int written = 0;
}

class K {
  final C = W();
  final A = W();
  final X = W();
}

class Fields {
  final dynamic p = K();
  final dynamic C = W();
  static final dynamic A = W();

  void go() {
    p.C.ofField(1);
    C.ofClass(2);
    A.ofStatic(3);
    print(C.twin(4));
  }
}

extension Hidden on K {
  dynamic get p => this;
  dynamic get A => W();

  void go() {
    p.C.ofExtension(5);
    A.ofExtension(6);
  }
}

void ofParameter(dynamic p) {
  p.C.ofPrefix(7);
  print(p.C.twin(8, y: 'e'));
  print(p.A.twin(9, y: 'f'));
  print(p.X.twin(10, y: 'g'));
  final f = p.A.torn;
  f(11);
  p.C.written = 12;
  print(p.C.written);
}

void ofLocals() {
  final dynamic p = K();
  p.A.ofLocal(13);
  final dynamic A = W();
  A.ofAlias(14);
}

void main() {
  print(p.C() is A);
  print('${p.C.twin(15)}, ${p.A.twin(16)}, ${p.X.twin(17)}');
  print('${C.twin(18)}, ${A.twin(19)}, ${X.twin(20)}');
  print(W().twin(21));
  W().torn(22);
  ofParameter(K());
  Fields().go();
  K().go();
  ofLocals();
}
