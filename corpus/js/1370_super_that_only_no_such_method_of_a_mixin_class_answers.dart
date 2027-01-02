// erro-de-compilacao
// What a `mixin class` passes on to its `noSuchMethod` is not in the application: the
// mixin over it has nothing concrete to call. FE161.
class Put {
  String put() => 'Put';
}

mixin class Over implements Put {
  Object? noSuchMethod(Invocation i) => 'nothing';
}

mixin Calls on Over {
  String above() => super.put();
}

class A extends Object with Over, Calls {}

void main() {
  print(A().above());
}
