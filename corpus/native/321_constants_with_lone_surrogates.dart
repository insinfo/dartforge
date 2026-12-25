// Two constants with different lone surrogates are different objects.
void main() {
  print(const ['\ud800'].single.codeUnitAt(0));
  print(const ['\ud801'].single.codeUnitAt(0));
  print(const ['\udc00x'].single.codeUnits);
  print(const ['x\udc01'].single.codeUnits);
  print(identical(const ['\ud800'], const ['\ud801']));
  print(identical(const ['\ud800'], const ['\ud800']));
  const a = '\ud83d', b = '\ude00';
  print(const ['$a$b'].single.codeUnits);
  print(const ['${a}x'].single.codeUnits);
  print(const {'\ud800': 1, '\ud801': 2, '\ufffd': 3}.length);
  print(const {'\ud800': 1, '\ud801': 2, '\ufffd': 3}['\ud801']);
}
