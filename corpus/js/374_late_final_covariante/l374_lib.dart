// A class whose implementer lives in another library (main.dart): its
// private field keeps an accessor pair whose setter checks, and the writes
// of this library go through it.
class L<T> {
  late final T _lf;
  T get lf => _lf;
}

String writeL(L<Object> l, Object v, String Function(void Function()) t) =>
    t(() => l._lf = v);
