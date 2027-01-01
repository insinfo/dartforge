// `(?<` between brackets is three characters, and does not make `\k` the reference of a name.
void main() {
  print(RegExp(r'[(?<a)]\k').hasMatch('(k'));
  print(RegExp(r'[(?<a>]+').stringMatch('x(?<a>y'));
  print(RegExp(r'[\](?<a>]\k').hasMatch(']k'));
  print(RegExp(r'(?<a>x)[(?<b>]\k<a>').hasMatch('x(x'));
  print(RegExp(r'\[(?<a>x)\k<a>').firstMatch('[xx')!.groupNames.toList());
  for (final source in [r'[(?<a)](?<b>x)\k', r'[(](?<b>x)\k<a>']) {
    try {
      print(RegExp(source).hasMatch('(xk'));
    } on FormatException {
      print('FormatException');
    }
  }
}
