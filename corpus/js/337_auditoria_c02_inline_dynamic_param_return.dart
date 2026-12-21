// prefer-inline with `dynamic` parameters: the function body has implicit
// downcasts (`return x;` to `bool`/`int`, `if (x)`, `!x`, `x && y`). The
// arguments' static types are subtypes of `dynamic`, so the call passes
// `plain_arguments`; the inlined body must keep the return/condition casts.

@pragma('dart2js:prefer-inline')
bool asBool(dynamic x) => x;

@pragma('dart2js:prefer-inline')
bool condDyn(dynamic x) {
  if (x) return true;
  return false;
}

@pragma('dart2js:prefer-inline')
bool notDyn(dynamic x) => !x;

@pragma('dart2js:prefer-inline')
bool andDyn(dynamic x, bool y) => x && y;

dynamic ident(dynamic v) => v;

@pragma('dart2js:prefer-inline')
bool viaCall(dynamic x) => ident(x);

@pragma('vm:prefer-inline')
int asInt(dynamic x) => x;

@pragma('vm:prefer-inline')
String asString(dynamic x) => x;

String tryIt(Object? Function() f) {
  try {
    return 'value ${f()}';
  } on TypeError {
    return 'TypeError';
  } on Error {
    return 'Error';
  }
}

void main() {
  print(tryIt(() => asBool(true)));
  print(tryIt(() => asBool(1)));
  print(tryIt(() => asBool(null)));
  print(tryIt(() => asBool('s')));
  print(tryIt(() => condDyn(true)));
  print(tryIt(() => condDyn(0)));
  print(tryIt(() => condDyn(null)));
  print(tryIt(() => notDyn(false)));
  print(tryIt(() => notDyn(1)));
  print(tryIt(() => andDyn(true, true)));
  print(tryIt(() => andDyn('x', true)));
  print(tryIt(() => viaCall(false)));
  print(tryIt(() => viaCall(2)));
  print(tryIt(() => asInt(3)));
  print(tryIt(() => asInt(3.5)));
  print(tryIt(() => asInt('3')));
  print(tryIt(() => asString('s')));
  print(tryIt(() => asString(1)));
  Object o = 7;
  print(tryIt(() => asBool(o)));
  // Used as a value (not under a `bool` context at the call site).
  final List<Object?> results = [];
  for (final Object? v in [true, 1, null]) {
    results.add(tryIt(() => asBool(v)));
  }
  print(results);
}
