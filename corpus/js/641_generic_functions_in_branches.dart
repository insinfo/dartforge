// sdk-wrong: UP63, language specification, "Generic Function Instantiation": the context instantiates any expression whose static type is a generic function type, also a variable in a branch of `?:`, `??` and of a `switch` expression. The front end does it only for the name of a function there, and refuses the variable: VM, dart2js and dartdevc, 3.6.2 and 3.14.5.
typedef OnInt = int Function(int);
typedef Generic = T Function<T>(T);

T same<T>(T x) => x;
int next(int x) => x + 1;

OnInt conditional(bool b, Generic f) => b ? f : next;
OnInt otherwise(bool b, Generic f) => b ? next : f;
OnInt ifNull(OnInt? g, Generic f) => g ?? f;
OnInt inSwitch(int n, Generic f) => switch (n) { 0 => f, _ => next };
OnInt nested(int n, Generic f) =>
    switch (n) { 0 => n == 0 ? f : next, _ => next };

void show(OnInt f) => print('${f is Generic} ${f(1)}');

void main() {
  show(conditional(true, same));
  show(conditional(false, same));
  show(otherwise(false, same));
  show(ifNull(null, same));
  show(ifNull(next, same));
  show(inSwitch(0, same));
  show(inSwitch(1, same));
  show(nested(0, same));
  const bool chosen = true;
  Generic local = same;
  OnInt declared = chosen ? local : next;
  show(declared);
  final list = <OnInt>[chosen ? local : next];
  show(list.single);
}
