// Code of the initial file that only the call of a part reaches.
String helper(int n) => 'helper $n';
String other(int n) => 'other $n';
int ofAlias() => 11;
int ofAliasField() => 12;

String run(int n, [int? extra]) {
  if (extra != null) {
    return helper(n + extra);
  }
  return 'plain $n';
}

class P {
  String text(int n, {int? more}) => more == null ? 'none' : other(n + more);
}

mixin Aliased {
  int m() => ofAlias();
}

class Root {
  final int k = ofAliasField();
  static int zero() => 0;
}

class Alias = Root with Aliased;

Alias? make(bool? yes) => yes == null ? null : Alias();
