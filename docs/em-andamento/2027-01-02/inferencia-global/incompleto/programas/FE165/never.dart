extension V on Never {
  void bare() { foo; foo(1); foo = 1; foo += 2; hashCode; toString(); }
  void said() { this.foo; this.foo(1); this.foo = 1; this.foo += 2; }
}
void main() { final Object f = (Never x) { V(x).bare(); V(x).said(); }; print(f is Function); }
