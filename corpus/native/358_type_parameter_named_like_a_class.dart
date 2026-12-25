// A type parameter hides whatever the library, or the class, calls the same.
import 'dart:convert' as Prefix;

class A {
  static String toString_() => 'class A';
}

int B = 1;
String C() => 'function C';

class Box<A, B> {
  static const D = 'static D';
  String get params => '$A $B ${A == int} ${[A, B]} ${identical(A, B)}';
  String method<C, D>() => '$A $B $C $D ${<C>[].runtimeType}';
  Type get type => A;
  String Function() get closure => () => '$A $B';
  Object nested() {
    String inner<A>() => '$A $B';
    return inner<double>();
  }

  factory Box.made() {
    print('factory $A $B');
    return Box();
  }
  Box() {
    print('constructor $A $B');
  }
}

extension Ext<A> on List<A> {
  Type get element => A;
}

extension type Wrapped<B>(B value) {
  Type get type => B;
}

Type top<A>() => A;
Type prefixed<Prefix>() => Prefix;

void main() {
  final box = Box<int, String>.made();
  print(box.params);
  print(box.method<bool, Null>());
  print(box.type);
  print(box.closure());
  print(box.nested());
  print(<num>[1].element);
  print(Wrapped<int>(1).type);
  print(top<String>());
  print(prefixed<int>());
  print('$A $B ${C()} ${A.toString_()} ${Box.D} ${Prefix.json.runtimeType}');
}
