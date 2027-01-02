int y = 1;
class Q {}
class C { const C(); final Object? v = 1 ~/ 0; }
class D { const D(); final Object? v = [Q()]; }
class E { const E(); final Object? v = [1]; }
class F { const F(); final Object? v = [1 ~/ 0]; }
