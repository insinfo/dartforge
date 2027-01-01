// The names of the types in the production file are short: `|` and a few letters. Text
// of the program with the same form names no type: it keeps nothing in the file.
const pattern = '[0-9]+(%|if|do|no)';

enum Unit {
  percent('%|if'),
  none('(|on)');

  const Unit(this.text);
  final String text;
}

extension on String {
  int get bars => split('|').length - 1;
}

String table(String a, int b) => '|$a|$b|if|';

void main() {
  final unit = RegExp(pattern);
  print(unit.firstMatch('12% 13if')![0]);
  print(unit.hasMatch('13if'));
  for (final u in Unit.values) {
    print('${u.text} ${u.text.bars}');
  }
  print(table('if', 2));
  print(const {'[|if]': '{|no}'});
  print(r'\d|if\|no' '|do');
  print('${unit.pattern.length} |if');
  print('|if' == '|' 'if');
  print('|if'.codeUnits);
  print('a |ge b |C |_ |Z |gi |Aj |aaaaaaaaaaaaa');
  print(#a);
}
