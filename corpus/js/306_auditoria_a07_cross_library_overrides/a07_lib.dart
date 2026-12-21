// Library of a07: base classes whose trivial getters, final fields and late
// fields are read in methods of this library. The overrides live in
// a07_cross_library_overrides.dart.

class State {
  int flags;
  State(this.flags);
}

class Base {
  final int id; // overridden by a getter in another library
  final State st; // overridden by a field in another library
  final int _priv; // a same-named private member exists in the other library
  final String tag; // implemented (not extended) in the other library
  late final int lateInit = id * 3; // overridden by a getter elsewhere
  late int lateNoInit; // public late without initializer
  Base(this.id, this.st, this._priv, this.tag);

  int get flags => st.flags; // chain getter
  bool get odd => id & 1 != 0; // operation getter
  int get priv => _priv;
  set flags(int f) => st.flags = f;
  void hook() {} // empty, overridden elsewhere

  // Reads every final field twice (hoisting candidates).
  String report() {
    hook();
    return '${id + id} ${st.flags + st.flags} ${_priv + _priv} $tag$tag '
        '${flags} $odd ${lateInit + lateInit}';
  }

  String readLate() {
    try {
      return 'late=${lateNoInit + lateNoInit}';
    } on Error {
      return 'late=Error';
    }
  }
}

String external(Base b) =>
    '${b.flags} ${b.odd} ${b.priv} ${b.id} ${b.tag} ${b.lateInit}';

String setFlags(Base b, int f) {
  b.flags = f;
  return 'flags->${b.st.flags}';
}

String callHook(Base b) {
  b.hook();
  return 'hooked';
}

mixin Mx on Base {
  String fromMixin() => '${flags + flags} ${id + id}';
}
