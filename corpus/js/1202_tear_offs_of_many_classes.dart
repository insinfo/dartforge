// A tear-off has the type of the method that the receiver's class runs, however many
// classes have one of their own.
abstract class A<E> {
  E read(String n);
}

class Wide implements A<int> {
  int read(Object? n) => 0;
}

class Same implements A<int> {
  int read(String n) => 1;
}

class Generic<T> implements A<T> {
  final T value;
  Generic(this.value);
  T read(Object n, [T? other]) => value;
}

class C0 implements A<int> {
  int read(Object n) => 0;
}

class C1 implements A<int> {
  int read(Object n) => 1;
}

class C2 implements A<int> {
  int read(Object n) => 2;
}

class C3 implements A<int> {
  int read(Object n) => 3;
}

class C4 implements A<int> {
  int read(Object n) => 4;
}

class C5 implements A<int> {
  int read(Object n) => 5;
}

class C6 implements A<int> {
  int read(Object n) => 6;
}

class C7 implements A<int> {
  int read(Object n) => 7;
}

class C8 implements A<int> {
  int read(Object n) => 8;
}

class C9 implements A<int> {
  int read(Object n) => 9;
}

class C10 implements A<int> {
  int read(Object n) => 10;
}

class C11 implements A<int> {
  int read(Object n) => 11;
}

class C12 implements A<int> {
  int read(Object n) => 12;
}

class C13 implements A<int> {
  int read(Object n) => 13;
}

class C14 implements A<int> {
  int read(Object n) => 14;
}

class C15 implements A<int> {
  int read(Object n) => 15;
}

class C16 implements A<int> {
  int read(Object n) => 16;
}

class C17 implements A<int> {
  int read(Object n) => 17;
}

class C18 implements A<int> {
  int read(Object n) => 18;
}

class C19 implements A<int> {
  int read(Object n) => 19;
}

class C20 implements A<int> {
  int read(Object n) => 20;
}

class C21 implements A<int> {
  int read(Object n) => 21;
}

class C22 implements A<int> {
  int read(Object n) => 22;
}

class C23 implements A<int> {
  int read(Object n) => 23;
}

class C24 implements A<int> {
  int read(Object n) => 24;
}

class C25 implements A<int> {
  int read(Object n) => 25;
}

class C26 implements A<int> {
  int read(Object n) => 26;
}

class C27 implements A<int> {
  int read(Object n) => 27;
}

class C28 implements A<int> {
  int read(Object n) => 28;
}

class C29 implements A<int> {
  int read(Object n) => 29;
}

class C30 implements A<int> {
  int read(Object n) => 30;
}

class C31 implements A<int> {
  int read(Object n) => 31;
}

class C32 implements A<int> {
  int read(Object n) => 32;
}

class C33 implements A<int> {
  int read(Object n) => 33;
}

class C34 implements A<int> {
  int read(Object n) => 34;
}

class C35 implements A<int> {
  int read(Object n) => 35;
}

class C36 implements A<int> {
  int read(Object n) => 36;
}

class C37 implements A<int> {
  int read(Object n) => 37;
}

class C38 implements A<int> {
  int read(Object n) => 38;
}

class C39 implements A<int> {
  int read(Object n) => 39;
}

class C40 implements A<int> {
  int read(Object n) => 40;
}

class C41 implements A<int> {
  int read(Object n) => 41;
}

class C42 implements A<int> {
  int read(Object n) => 42;
}

class C43 implements A<int> {
  int read(Object n) => 43;
}

class C44 implements A<int> {
  int read(Object n) => 44;
}

class C45 implements A<int> {
  int read(Object n) => 45;
}

class C46 implements A<int> {
  int read(Object n) => 46;
}

class C47 implements A<int> {
  int read(Object n) => 47;
}

class C48 implements A<int> {
  int read(Object n) => 48;
}

class C49 implements A<int> {
  int read(Object n) => 49;
}

class C50 implements A<int> {
  int read(Object n) => 50;
}

class C51 implements A<int> {
  int read(Object n) => 51;
}

class C52 implements A<int> {
  int read(Object n) => 52;
}

class C53 implements A<int> {
  int read(Object n) => 53;
}

class C54 implements A<int> {
  int read(Object n) => 54;
}

class C55 implements A<int> {
  int read(Object n) => 55;
}

class C56 implements A<int> {
  int read(Object n) => 56;
}

class C57 implements A<int> {
  int read(Object n) => 57;
}

class C58 implements A<int> {
  int read(Object n) => 58;
}

class C59 implements A<int> {
  int read(Object n) => 59;
}

class C60 implements A<int> {
  int read(Object n) => 60;
}

class C61 implements A<int> {
  int read(Object n) => 61;
}

class C62 implements A<int> {
  int read(Object n) => 62;
}

class C63 implements A<int> {
  int read(Object n) => 63;
}

class C64 implements A<int> {
  int read(Object n) => 64;
}

class C65 implements A<int> {
  int read(Object n) => 65;
}

class C66 implements A<int> {
  int read(Object n) => 66;
}

class C67 implements A<int> {
  int read(Object n) => 67;
}

class C68 implements A<int> {
  int read(Object n) => 68;
}

class C69 implements A<int> {
  int read(Object n) => 69;
}

void describe(A<Object?> a) {
  final f = a.read;
  print([
    f is Object? Function(Object?),
    f is Object? Function(Object),
    f is int Function(String),
    f is String Function(Object, [String?]),
  ]);
}

Future<void> later(A<Object?> a) async {
  await null;
  final f = a.read;
  print([f is Object? Function(Object), f('x')]);
}

void main() async {
  describe(Wide());
  describe(Same());
  describe(Generic<String>('s'));
  final all = <A<int>>[
    C0(),
    C1(),
    C2(),
    C3(),
    C4(),
    C5(),
    C6(),
    C7(),
    C8(),
    C9(),
    C10(),
    C11(),
    C12(),
    C13(),
    C14(),
    C15(),
    C16(),
    C17(),
    C18(),
    C19(),
    C20(),
    C21(),
    C22(),
    C23(),
    C24(),
    C25(),
    C26(),
    C27(),
    C28(),
    C29(),
    C30(),
    C31(),
    C32(),
    C33(),
    C34(),
    C35(),
    C36(),
    C37(),
    C38(),
    C39(),
    C40(),
    C41(),
    C42(),
    C43(),
    C44(),
    C45(),
    C46(),
    C47(),
    C48(),
    C49(),
    C50(),
    C51(),
    C52(),
    C53(),
    C54(),
    C55(),
    C56(),
    C57(),
    C58(),
    C59(),
    C60(),
    C61(),
    C62(),
    C63(),
    C64(),
    C65(),
    C66(),
    C67(),
    C68(),
    C69(),
  ];
  describe(all.first);
  describe(all.last);
  print(all.every((a) => a.read is int Function(Object)));
  for (final a in <A<Object?>>[Wide(), Same(), Generic<String>('s'), all[40]]) {
    await later(a);
  }
}
