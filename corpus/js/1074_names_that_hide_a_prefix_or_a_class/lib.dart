class C {
  static String twin(int x) => 'static $x';
}

typedef A = C;

extension X on int {
  static String twin(int x) => 'extension $x';
}
