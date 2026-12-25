// sdk-wrong: UP43, language specification, "Mixin Application" and mixin type argument inference (`accepted/2.1/super-mixins`): the argument of the mixin is the one that makes `A<Object>` a superinterface, so `M` is `M<Object>`. The front end of 3.6.2 and 3.14.5 takes the bound `Object` for a missing one and infers `dynamic`.
class A<T> {}

mixin M<T> on A<T> {
  Type get t => T;
}

mixin N<T> on A<List<T>> {
  Type get t => T;
}

class B extends A<Object> with M {}

class C extends A<List<Object>> with N {}

void main() {
  print([B().t, C().t]);
  print([B() is M<Object>, B() is M<String>]);
}
