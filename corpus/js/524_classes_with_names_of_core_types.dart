// A declaration of the program with the name of a core type comes first.
class Never {
  int v = 3;
}

class Null {
  int w = 4;
}

class Comparable {}

class num {}

class Tree<Never> {
  final Never value;
  Tree(this.value);
}

Never never() => Never();
Null null_() => Null();
List<Never> nevers() => [Never()];
Null? nothing() => null;

void main() {
  print(never().v);
  Never n = never();
  print(n.v);
  print(null_().w);
  Null k = null_();
  print(k.w);
  print(nevers().first.v);
  print(nothing());
  print(Tree<int>(5).value);
  Object? o = 1, z;
  print(<Never>[] is List<Null>);
  print((n as Object) is Never);
  print(o is Never);
  print(o is Never?);
  print(o is Null);
  print(z is Null);
  print(z is Null?);
  int i = 2;
  bool b = true;
  double d = 1.5;
  print(i is Comparable);
  print(o is Comparable);
  print(b is Comparable);
  print(i is num);
  print(d is num);
  print(o is num);
  print(num() is num);
  print(<num>[] is List<int>);
  print(<int>[] is List<num>);
  print(<Comparable>[] is List<Object>);
  try {
    print(o as Comparable);
  } on TypeError {
    print('TypeError');
  }
}
