import 'dart:async';

extension type Id(String v) {}

String f(Id x) => '${x.v}';
Id made() => Id('a');

String t(Object? Function() f) {
  try {
    return '${f()}';
  } on TypeError {
    return 'TypeError';
  }
}

final saved = <Object? Function()>[];

void main() {
  Timer.periodic(Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v2 ${saved.map(t).join(' ')}');
