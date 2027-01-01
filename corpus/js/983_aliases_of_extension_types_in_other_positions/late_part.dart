typedef LateAlias = Late;

extension type Late(int value) {
  Late.negated(int value) : this(-value);
  static String name() => 'late';
}
