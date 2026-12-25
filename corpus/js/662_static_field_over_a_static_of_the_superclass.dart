// A static field with a literal has the name of a static of a superclass: a field
// that is computed, a getter, a setter alone or a `late` one. They are other
// variables, and the initialization of one does not write the other.
int calls = 0;
int compute() => ++calls;

class A {
  static int x = compute();
  static final y = compute() * 10;
  static int z = 3;
  static int get g => 7;
  static set s(int v) => print('A.s= $v');
  static late int l;
}

class B extends A {
  static int x = 100;
  static int y = 200;
  static int z = 300;
  static int g = 400;
  static int s = 500;
  static int l = 600;
}

class C extends B {
  static const x = 1;
  static String? y;
  static final bool z = true;
}

void main() {
  print([B.x, B.y, B.z, B.g, B.s, B.l]);
  B.x++;
  B.g++;
  B.s++;
  print([A.x, A.y, A.z, A.g]);
  A.x = 9;
  A.s = 1;
  A.l = 5;
  print([B.x, B.y, B.z, B.g, B.s, B.l, A.l]);
  print([C.x, C.y, C.z]);
  C.y = 'c';
  print([A.x, A.y, B.x, B.y, C.y]);
}
