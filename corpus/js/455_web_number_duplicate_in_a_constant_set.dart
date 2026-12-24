// erro-de-compilacao
// On the web `1.0` and `1` are one number, so the constant set repeats an
// element (dart2js and dartdevc refuse it as a duplicate); the VM refuses the
// double itself, which has no primitive equality there. Either way the program
// does not compile, at the same line.
void main() {
  print(const {1.0, 1});
}
