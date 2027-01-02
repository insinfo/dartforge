import 'dart:async';

extension type Id(int v) {}

String f(Id x) => '${x.v}';
Id made() => Id(1);

String t(Object? Function() f) {
  try {
    return '${f()}';
  } on TypeError {
    return 'TypeError';
  }
}

final saved = <Object? Function()>[];

void main() {
  saved.addAll([() => f(Id(1)), () => made().v]);
  Timer.periodic(Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 ${saved.map(t).join(' ')}');
