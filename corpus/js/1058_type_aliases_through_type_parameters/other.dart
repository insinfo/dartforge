class Base {
  String who() => 'other.Base';
}

// Same name as the parameter of `Id2`.
class X {
  String who() => 'other.X';
}

typedef Id2<X> = X;
typedef BL = Id2<Base>;
