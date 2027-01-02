// Each class is made by the part of one import and, later, by another one, and has
// a function that only its constructor uses.
int helper(int n) {
  int s = 0;
  for (int i = 0; i < n; i++) {
    s += i;
  }
  return s;
}

int ofNested() => helper(3);
int ofDirect() => helper(4);
int ofNamed() => helper(5);
int ofAliased() => helper(6);
int ofFactory() => helper(7);
int ofTorn() => helper(8);
int ofStatic() => helper(9);
int ofField() => helper(10);
int ofWritten(int v) => helper(v);

class Nested {
  final int v;
  Nested() : v = ofNested();
}

class Direct {
  final int v;
  Direct() : v = ofDirect();
}

class Named {
  final int v;
  Named.other() : v = ofNamed();
}

class Aliased {
  final int v;
  Aliased() : v = ofAliased();
}

typedef Alias = Aliased;

class Made {
  final int v;
  Made._(this.v);
  factory Made() => Made._(ofFactory());
}

class Torn {
  final int v;
  Torn() : v = ofTorn();
}

class Statics {
  static int make() => ofStatic();
}

class Fields {
  final int v = ofField();
}

set written(int v) => print('written ${ofWritten(v)}');
