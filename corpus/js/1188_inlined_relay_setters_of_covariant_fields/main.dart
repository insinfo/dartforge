// A setter that only writes a covariant field of another object is written
// in place at its call; the write still checks the value, for a public
// field and for a private one (JS310).
class Pub<T> {
  T? last;
}

class Priv<T> {
  T? _last;
  T? get last => _last;
}

class Holder {
  final Pub<Object> pub = Pub<int>();
  final Priv<Object> priv = Priv<int>();
  set pubRelay(Object v) => pub.last = v;
  set privRelay(Object v) => priv._last = v;
}

void attempt(String what, void Function() f) {
  try {
    f();
    print('$what: stored');
  } on TypeError {
    print('$what: TypeError');
  }
}

void main() {
  final h = Holder();
  attempt('pub relay', () => h.pubRelay = 's');
  attempt('priv relay', () => h.privRelay = 's');
  h.pubRelay = 1;
  h.privRelay = 2;
  print('${h.pub.last} ${h.priv.last}');
}
