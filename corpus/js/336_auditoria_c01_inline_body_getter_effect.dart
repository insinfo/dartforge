// prefer-inline: the inlined body reads an identifier that is not a
// parameter (a top-level getter, a lazily initialized top-level final) whose
// evaluation has an effect that changes the variable/field passed as an
// argument. `reads_after_call` only treats Call nodes as effects, so a plain
// name or `this` field argument may be read in place *after* the getter ran.
// Also: a caller local with the same name as a top-level the body reads.

bool flag = true;
void Function()? hook;
int lazyRuns = 0;

bool get bump {
  flag = false;
  hook?.call();
  return true;
}

final bool lazyTop = () {
  lazyRuns++;
  hook?.call();
  return true;
}();

@pragma('dart2js:prefer-inline')
bool afterGetter(bool a) => bump && a;

@pragma('vm:prefer-inline')
bool guardThenRead(bool a) {
  if (!bump) return false;
  return a;
}

@pragma('dart2js:prefer-inline')
bool afterLazy(bool a) => lazyTop && a;

@pragma('dart2js:prefer-inline')
bool callParamThenRead(bool Function() f, bool a) => f() && a;

bool mode = false;

@pragma('dart2js:prefer-inline')
bool withMode(bool a) => a && mode;

class Box {
  bool on = true;
  bool test() => afterGetter(on);
  bool testThis() => afterGetter(this.on);
  bool testGuard() => guardThenRead(on);
}

void shadow() {
  var mode = true;
  print(['shadow', withMode(mode), mode]);
}

void main() {
  flag = true;
  print(['top', afterGetter(flag), flag]);
  flag = true;
  print(['topGuard', guardThenRead(flag), flag]);

  var local = true;
  hook = () {
    local = false;
  };
  print(['local', afterGetter(local), local]);
  local = true;
  print(['localGuard', guardThenRead(local), local]);
  local = true;
  print(['lazy', afterLazy(local), local, lazyRuns]);
  local = true;
  print(['lazy2', afterLazy(local), local, lazyRuns]);
  local = true;
  print([
    'param',
    callParamThenRead(() {
      local = false;
      return true;
    }, local),
    local
  ]);
  hook = null;

  final b = Box();
  hook = () {
    b.on = false;
  };
  print(['field', b.test(), b.on]);
  b.on = true;
  print(['fieldThis', b.testThis(), b.on]);
  b.on = true;
  print(['fieldGuard', b.testGuard(), b.on]);
  hook = null;

  shadow();
}
