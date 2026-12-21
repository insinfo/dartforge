// Library A of a05: a class with private trivial accessors and an empty
// private method, read through receivers of static type C inside this
// library.

class Data {
  int flags = 0;
}

class C {
  final int _v;
  final Data _d;
  C(this._v, this._d);
  int get _x => _v; // private trivial getter
  int get _flags => _d.flags; // private chain getter
  set _flags(int f) => _d.flags = f; // private trivial setter
  void _hook() {} // private empty method
  int get pub => _v;
}

String readX(C c) {
  try {
    return 'x=${c._x}';
  } on NoSuchMethodError {
    return 'x=NoSuchMethodError';
  } on Error {
    return 'x=Error';
  }
}

String readFlags(C c) {
  try {
    return 'flags=${c._flags}';
  } on NoSuchMethodError {
    return 'flags=NoSuchMethodError';
  } on Error {
    return 'flags=Error';
  }
}

String writeFlags(C c, int f) {
  try {
    c._flags = f;
    return 'write ok';
  } on NoSuchMethodError {
    return 'write=NoSuchMethodError';
  } on Error {
    return 'write=Error';
  }
}

String hook(C c) {
  try {
    c._hook();
    return 'hook ok';
  } on NoSuchMethodError {
    return 'hook=NoSuchMethodError';
  } on Error {
    return 'hook=Error';
  }
}
