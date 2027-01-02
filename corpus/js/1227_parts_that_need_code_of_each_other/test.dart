// Classes the initial file only tests.
class Kind {
  final int n;
  Kind(this.n);
}

class Other extends Kind {
  Other(super.n);
  int get twice => n * 2;
}

class Failure implements Exception {
  final String text;
  Failure(this.text);
}

bool isKind(Object? o) => o is Kind;
Object? asOther(Object? o) => o is Other ? o.twice : 'not Other';
String shape(Object? o) => switch (o) {
      Other(:final twice) => 'other $twice',
      Kind(:final n) => 'kind $n',
      _ => 'none',
    };

String guarded(void Function() f) {
  try {
    f();
    return 'done';
  } on Failure catch (e) {
    return 'failure ${e.text}';
  } catch (e) {
    return 'error';
  }
}
