// A getter gives the function that a member written in the place of its call runs: the getter runs after the arguments of that
// call are read, and the change it makes does not reach them.
class A {
  void Function() change = () {};

  String Function(int) get member {
    change();
    return (x) => 'member $x';
  }

  @pragma('dart2js:prefer-inline')
  String ofThis(int p) => member(p);
}

void Function() hook = () {};

String Function(int) get top {
  hook();
  return (x) => 'top $x';
}

String plain(A a, int p) => a.member(p);

@pragma('dart2js:prefer-inline')
String arrow(A a, int p) => a.member(p);

@pragma('dart2js:prefer-inline')
String block(A a, int p) {
  return a.member(p);
}

@pragma('dart2js:prefer-inline')
String ofTop(int p) => top(p);

void main() {
  final a = A();
  var x = 1;
  a.change = () => x++;
  hook = a.change;
  print(plain(a, x));
  print(arrow(a, x));
  print(block(a, x));
  print(a.ofThis(x));
  print(ofTop(x));
  print(x);
}
