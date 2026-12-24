// @dart=2.19
// A switch without patterns takes a case of an integral double on the web.
String kind(num n) {
  switch (n) {
    case 1.0:
      return 'one';
    default:
      return 'other';
  }
}
