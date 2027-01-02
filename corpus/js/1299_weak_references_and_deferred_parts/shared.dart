@pragma('weak-tearoff-reference')
Function? weak(Function? value) => value;

void show(String name, Object? Function() value) {
  try {
    print('$name: ${value()}');
  } catch (_) {
    print('$name: error');
  }
}

int ofMain() => 1;
int ofAlias() => 2;
int ofVariable() => 3;
int ofField() => 4;
int ofChain() => chained() + Chained().five;
int chained() => 1;
int ofType() => 6;
int ofArgument() => 7;
int ofPart() => 8;

// Of parts alone: the class of the target comes with it.
int ofKept() => 20;

class PartStatics {
  static int method() => 21;
}

// The initial file has the class and makes no object of it.
class Kept {
  static String here() => 'kept';
  final Object? value = weak(ofKept)!();
}

class Chained {
  int five = 5;
}

class Statics {
  static int method() => 10;
}

extension Ext on int {
  static int method() => 11;
}
