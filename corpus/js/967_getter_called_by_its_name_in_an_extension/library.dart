int arg(int x) {
  print('arg $x');
  return x;
}

Future<int> later(int x) async {
  await null;
  print('await $x');
  return x;
}

String Function(Object?) get imported {
  print('get imported');
  return (x) => 'imported $x';
}

String Function(Object?) get shown {
  print('get shown');
  return (x) => 'shown $x';
}
