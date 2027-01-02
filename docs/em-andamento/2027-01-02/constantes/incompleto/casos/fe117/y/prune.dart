const bool yes = true, no = false;
int runs = 0;
class OnlyHere { int v = 3; int m() => v; }
Object? never() { runs++; return OnlyHere().m(); }
Object? never2() { runs++; return OnlyHere().m(); }
Object? never3() { runs++; return OnlyHere().m(); }
void f([Object? x = yes ? 1 : const []]) => print(x);
void main() {
  print(yes ? 1 : never());
  print(no && never2() == 1);
  print([if (no) never3()]);
  print(null ?? 4);
  f();
  final l = [if (yes) 1 else OnlyHere().v];
  print(l);
}
