@pragma('weak-tearoff-reference')
Function? weak(Function? value) => value;

class OfMain {
  OfMain();
  String toString() => 'of main';
}

class Base {
  int base = 1;
}

class Made extends Base {
  Made();
  String toString() => 'made: $base';
}

class Implicit {
  String toString() => 'implicit';
}
