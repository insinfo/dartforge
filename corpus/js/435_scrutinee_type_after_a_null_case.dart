// A `case` promotes the scrutinee from the type it had where the `switch`
// began: after `null =>` it reads as `Object`, and is still promoted to an
// extension type that is no subtype of `Object`.
extension type Tagged._((Object?, int) _info) {
  Tagged(Object? value, int tag) : this._((value, tag));
  Object? get value => _info.$1;
  int get tag => _info.$2;
}

extension type Count(int n) {
  String get text => 'count $n';
}

String tagged(Tagged t) => '${t.tag}:${t.value}';

String expression(Object? o) => switch (o) {
      null => 'null',
      String() => o.toUpperCase(),
      Tagged() when tagged(o).length > 5 => 'long ${o.tag}',
      Tagged() => tagged(o),
      Count() => o.text,
      _ => 'other ${o.hashCode == o.hashCode}',
    };

String statement(Object? o) {
  switch (o) {
    case null:
      return 'null';
    case Count():
      final f = () => o.text;
      return f();
    case Tagged():
      return tagged(o);
    default:
      final Object value = o;
      return '$value';
  }
}

class Holder {
  final Object? _o;
  Holder(this._o);

  String field() => switch (_o) {
        null => 'null',
        Count() => _o.text,
        Tagged() => tagged(_o),
        _ => 'other',
      };
}

void main() {
  for (final o in [null, 3, 'text', Tagged('a', 1), Tagged('value', 2), 1.5]) {
    print('${expression(o)} ${statement(o)} ${Holder(o).field()}');
  }
}
