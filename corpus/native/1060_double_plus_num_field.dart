// A `double` plus a `num` read from a field: the conversion runs Dart code only to
// build its error, in a native scope of its own, so the prepared reference counting
// accepts the function, and the object that holds the field lives past the conversion.
class Sample {
  num value;
  Sample? next;
  Sample(this.value, [this.next]);
}

@pragma('vm:never-inline')
double total(Sample? first) {
  var d = 0.5;
  for (var s = first; s != null; s = s.next) {
    d += s.value;
  }
  return d;
}

@pragma('vm:never-inline')
double ofTheLastUse(num Function() make) {
  double d = 1;
  d += Sample(make()).value;
  d -= Sample(make()).value;
  d *= Sample(make(), Sample(3)).next!.value;
  return d;
}

@pragma('vm:never-inline')
double cast(Object? o) {
  double d = 1;
  d += o as num;
  return d;
}

void main() {
  print(total(Sample(1, Sample(2.25, Sample(-3)))));
  print(total(Sample(1 << 62)));
  print(total(null));
  var calls = 0;
  print(ofTheLastUse(() => ++calls));
  var n = 0;
  print(ofTheLastUse(() => n++ == 0 ? 0x7fffffffffffffff : 2.5));
  Sample? list;
  for (var i = 0; i < 20000; i++) {
    list = Sample(i.isEven ? i : i / 4, list);
  }
  print(total(list));
  print(cast(7));
  for (final bad in [null, 'text', true]) {
    try {
      print(cast(bad));
    } on TypeError {
      print('TypeError');
    }
  }
}
