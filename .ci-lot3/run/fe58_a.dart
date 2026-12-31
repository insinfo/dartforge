// expect:
class Local {
  int x = 70;
  int f() => x + 2;
}
Local p = Local();
Local later = Local();
void main() {}
