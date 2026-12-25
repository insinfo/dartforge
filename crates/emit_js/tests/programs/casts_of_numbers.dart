void t(String n, Object? Function() f) {
  try {
    print('$n ${f()}');
  } on TypeError {
    print('$n TypeError');
  }
}

void main() {
  num n = 1, h = 1.5;
  Object o = 2.0;
  dynamic d = 3;
  t('literal to double', () => 1 as double);
  t('literal to int', () => 1.0 as int);
  t('fraction to int', () => 1.5 as int);
  t('num to double', () => n as double);
  t('num to int', () => h as int);
  t('Object to int', () => o as int);
  t('dynamic to double', () => d as double);
  t('list of doubles', () => [1] as List<double>);
  t('list of num', () => <num>[1] as List<int>);
  t('record', () => (1, 2.0) as (double, int));
}
