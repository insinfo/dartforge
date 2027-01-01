// A record with a named field that the library reads without a type: the fields
// of a record answer to an untyped access, whoever compiled the access.
import 'dart:collection';
import 'dart:convert';

void attempt(String what, Object? Function() body) {
  try {
    print('$what: ${body()}');
  } catch (e) {
    print('$what: ${e.runtimeType}');
  }
}

/// The accesses of generic code of the program to a value of an unknown type.
class Reader<T> {
  final T value;
  Reader(this.value);
  dynamic get length => (value as dynamic).length;
  dynamic get isEmpty => (value as dynamic).isEmpty;
  dynamic moveNext() => (value as dynamic).moveNext();
  dynamic get current => (value as dynamic).current;
  dynamic call(Object? x) => (value as dynamic).call(x);
  dynamic toJson() => (value as dynamic).toJson();
  dynamic add(Object? a, {Object? by}) => (value as dynamic).add(a, by: by);
}

typedef Walk = ({bool Function() moveNext, int current, int length});

class Plain {
  Object? toJson() => 'plain';
}

Object? nested(int depth) => depth == 0 ? 'end' : (toJson: () => [nested(depth - 1)]);

void main() {
  // `jsonEncode` calls `toJson` of whatever is not a basic value.
  attempt('toJson', () => jsonEncode((toJson: () => {'a': 1})));
  attempt('in a list', () => jsonEncode([1, (toJson: () => [2, (toJson: () => 'x')])]));
  attempt('in a map', () => jsonEncode({'k': (toJson: () => null)}));
  attempt('deep', () => jsonEncode(nested(6)));
  attempt('with positional fields', () => jsonEncode((7, 8, toJson: () => 9)));
  attempt('with other names', () => jsonEncode((a: 1, toJson: () => 2, z: 3)));
  attempt('const', () => jsonEncode(const (toJson: constant)));
  attempt('object with call', () => jsonEncode((toJson: Callable())));
  attempt('tear-off', () => jsonEncode((toJson: Plain().toJson)));
  attempt('optional parameter', () => jsonEncode((toJson: ([int x = 4]) => x)));
  attempt('json.encoder', () => json.encoder.convert((toJson: () => 5)));
  attempt('indented', () => JsonEncoder.withIndent(' ').convert([(toJson: () => 5)]));
  attempt('utf8', () => utf8.decode(JsonUtf8Encoder().convert((toJson: () => 'é'))));

  // What fails goes to the exception of the encoder, or through it.
  attempt('field that is no function', () => jsonEncode((toJson: 1)));
  attempt('null field', () => jsonEncode((toJson: null)));
  attempt('wrong parameters', () => jsonEncode((toJson: (int x) => x)));
  attempt('no such field', () => jsonEncode((other: 1)));
  attempt('positional only', () => jsonEncode((1, 2)));
  attempt('throws', () => jsonEncode((toJson: () => throw StateError('s'))));
  attempt('not encodable', () => jsonEncode((toJson: () => Object())));
  attempt('itself', () {
    late Object record;
    record = (toJson: () => record);
    return jsonEncode(record);
  });
  attempt('toEncodable', () => jsonEncode((a: 1), toEncodable: (dynamic r) => r.a));

  // The same names in untyped accesses of the program.
  var left = 2;
  final Walk walk = (moveNext: () => left-- > 0, current: 7, length: 3);
  final reader = Reader(walk);
  attempt('length', () => reader.length);
  attempt('current', () => reader.current);
  attempt('moveNext', () => [reader.moveNext(), reader.moveNext(), reader.moveNext()]);
  attempt('isEmpty', () => reader.isEmpty);
  attempt('call', () => Reader((call: (Object? x) => 'called $x')).call(1));
  attempt('add', () => Reader((add: (Object? a, {Object? by}) => '$a $by')).add(1, by: 2));
  attempt('add without the name', () => Reader((add: (Object? a) => a)).add(1, by: 2));
  attempt('toJson in the program', () => Reader((toJson: () => 'p')).toJson());

  // Fields named like members of the collections do not make one.
  final Object many = (length: 2, iterator: 1, moveNext: 2, current: 3, call: 4);
  print([many is Iterable, many is Iterator, many is Function, many is Record]);
  print(many);
  final map = HashMap<Object, int>()..[many] = 1;
  print(map[(length: 2, iterator: 1, moveNext: 2, current: 3, call: 4)]);
  print({(toJson: 1): 'a', (toJson: 1): 'b'});
}

Object? constant() => 'constant';

class Callable {
  Object? call() => 'callable';
}
