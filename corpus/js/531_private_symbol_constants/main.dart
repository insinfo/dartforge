// Private symbols of two libraries and a part in constants, collections, defaults and patterns (JS62).
import 'other.dart' as other;
part 'part.dart';

const local = #_x;
const unscoped = Symbol('_x');
const keys = {local, other.key, unscoped};
const table = {local: 1, other.key: 2, unscoped: 3};
const same = local == other.key;
const canonical = identical([local], [other.key]);

String classify(Symbol key) {
  switch (key) {
    case #_x:
      return 'local';
    case other.key:
      return 'other';
    default:
      return 'unscoped';
  }
}

void main() {
  print('private: ${local == other.key} ${identical(local, other.key)}');
  print('part: ${identical(partKey, local)} ${identical(partRecord, const (#_x, named: [#_x]))}');
  print('public: ${identical(other.shared, #x)} ${#x == Symbol("x")}');
  print('constructor: ${local == unscoped} ${local == Symbol("_x")}');
  print('display: $local ${other.key} $unscoped');
  print('qualified: ${#_a.b == other.qualified} ${#a._b == other.publicFirst} ${#_a.b}');
  print('operators: ${identical(#+, other.plus)} ${identical(#[]=, other.put)}');
  print('folded: $same $canonical');
  print('list: ${identical(other.list, const [local])} ${identical(other.list, const [other.key])}');
  print('map: ${identical(other.map, const {local: #x})} ${identical(other.map, const {other.key: #x})}');
  print('set: ${identical(other.set, const {local})} ${identical(other.set, const {other.key})}');
  print('record: ${identical(partRecord, other.record)} ${identical(other.record, const (other.key, named: [other.key]))}');
  print('box: ${identical(other.box, const other.Box(local))} ${identical(other.box, const other.Box(other.key))}');
  print('defaults: ${other.defaultKey() == local} ${other.defaultKey() == other.box.value}');
  print('keys: ${keys.length} ${table[partKey]} ${table[other.key]} ${table[Symbol("_x")]}');
  print('switch: ${classify(partKey)} ${classify(other.key)} ${classify(unscoped)}');
  print(switch (other.record) { (#_x, named: _) => 'local', (other.key, named: _) => 'other', _ => '?' });
  if (table case {#_x: final a, other.key: final b}) print('map pattern: $a $b');
}
