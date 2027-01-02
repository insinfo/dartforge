// erro-de-compilacao
// ddc-wrong: dartdevc 3.6.2 and 3.14.5 take the constant set, with the element 0 (UP218).
// On the web -0.0 is an integer, with primitive equality, and -0.0 == 0.0, so
// the constant set repeats an element (dart2js takes it, with two elements).
// The VM refuses the double itself, which has no primitive equality there.
// Either way the program does not compile, at the same line.
void main() {
  print(const {-0.0, 0.0});
}
