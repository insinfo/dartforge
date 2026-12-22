// A library with a private abstract member: a class of another library that
// implements the interface and has `noSuchMethod` gets a forwarder for it that
// throws `NoSuchMethodError` instead of calling that `noSuchMethod`.
abstract class Priv {
  int _p();
  int get _g;
  int pub();
}

String chamaPrivado(Priv x) {
  try {
    return '${x._p()}';
  } on NoSuchMethodError {
    return 'NoSuchMethodError';
  }
}

String lePrivado(Priv x) {
  try {
    return '${x._g}';
  } on NoSuchMethodError {
    return 'NoSuchMethodError';
  }
}
