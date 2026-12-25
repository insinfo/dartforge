void main() {
  final text = '${RegExp('a\x00b', multiLine: true)}';
  print('${text.length} ${text.codeUnits}');
  print(Error.safeToString((1, 'a\x00b')).codeUnits);
}
