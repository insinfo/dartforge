// erro-de-compilacao
// ddc-wrong: dartdevc 3.6.2 and 3.14.5 take the constant map, with one key, (0, a) (UP218).
// On the web -0.0 is an integer, with primitive equality, and -0.0 == 0, so
// the constant map repeats a key, also inside a record (dart2js takes it, with
// one key, (-0.0, a)). The VM refuses the double itself, which has no primitive
// equality there. Either way the program does not compile, at the same line.
void main() {
  print(const {(-0.0, 'a'): 1, (0, 'a'): 2});
}
