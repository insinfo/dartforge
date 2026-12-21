// prefer-inline and identity guard: an argument the body never reads (or
// reads once) must still be evaluated, once, in order: a late local that
// throws when unassigned, a lazy late local with an initializer, a lazily
// initialized top-level final, a static final.

int inits = 0;
final int lazyTop = () {
  inits++;
  return 1;
}();

class S {
  static final int lazyStatic = () {
    inits += 10;
    return 2;
  }();
}

@pragma('dart2js:prefer-inline')
bool second(Object? a, bool b) => b;

@pragma('dart2js:prefer-inline')
bool firstOnly(bool a, [Object? b]) => a;

bool same(Object? a, Object? b, [Object? unused]) {
  if (identical(a, b)) return true;
  return false;
}

void main() {
  print([second(lazyTop, true), inits]);
  print([second(S.lazyStatic, true), inits]);
  print([firstOnly(true, lazyTop), inits]);

  late int lateLocal;
  if (inits < 0) lateLocal = 0;
  try {
    print(second(lateLocal, true));
  } on Error {
    print('late error 1');
  }
  try {
    print(firstOnly(true, lateLocal));
  } on Error {
    print('late error 2');
  }
  try {
    print(same(1, 1, lateLocal));
  } on Error {
    print('late error 3');
  }
  try {
    print(same(lateLocal, lateLocal));
  } on Error {
    print('late error 4');
  }

  late final int lazyLocal = () {
    inits += 100;
    return 2;
  }();
  print([second(lazyLocal, true), inits]);
  print([second(lazyLocal, false), inits]);

  late bool lateFlag;
  if (inits < 0) lateFlag = false;
  try {
    print(second(true, lateFlag));
  } on Error {
    print('late error 5');
  }
  lateFlag = true;
  print(second(0, lateFlag));
}
