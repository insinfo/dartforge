// What a fromJson does, in a program without interop. Least time of the batches, in ns.
import 'dart:convert';

final _watch = Stopwatch()..start();
double now() => _watch.elapsedMicroseconds / 1000;

int sink = 0;

class Item {
  Item(this.id, this.name, this.price, this.active, this.tags, this.extra);
  final int id;
  final String name;
  final double price;
  final bool active;
  final List<String> tags;
  final Map<String, dynamic> extra;

  factory Item.fromJson(Map<String, dynamic> json) => Item(
        json['id'] as int,
        json['name'] as String,
        (json['price'] as num).toDouble(),
        json['active'] as bool,
        (json['tags'] as List).cast<String>(),
        json['extra'] as Map<String, dynamic>,
      );

  // The shape that json_serializable writes.
  factory Item.generated(Map<String, dynamic> json) => Item(
        (json['id'] as num).toInt(),
        json['name'] as String,
        (json['price'] as num).toDouble(),
        json['active'] as bool? ?? false,
        (json['tags'] as List<dynamic>?)?.map((e) => e as String).toList() ?? const [],
        Map<String, dynamic>.from(json['extra'] as Map),
      );
}

@pragma('dart2js:noInline')
int walk(Object? value) {
  if (value is Map) {
    var n = 1;
    value.forEach((_, v) => n += walk(v));
    return n;
  }
  if (value is List) {
    var n = 1;
    for (final v in value) {
      n += walk(v);
    }
    return n;
  }
  return 1;
}

@pragma('dart2js:noInline')
int kinds(Object? value) {
  if (value == null) return 1;
  if (value is String) return 2;
  if (value is int) return 3;
  if (value is double) return 4;
  if (value is bool) return 5;
  if (value is Map<String, dynamic>) return 6;
  if (value is List<dynamic>) return 7;
  return 8;
}

final rows = <(String, int, int Function())>[];
void add(String name, int n, int Function() f) => rows.add((name, n, f));

void tests(String name, List<Object?> all) {
  final n = all.length;
  add('is_map_$name', n, () { var c = 0; for (var i = 0; i < n; i++) { if (all[i] is Map) c++; } return c; });
  add('is_map_string_$name', n, () { var c = 0; for (var i = 0; i < n; i++) { if (all[i] is Map<String, dynamic>) c++; } return c; });
  add('is_list_$name', n, () { var c = 0; for (var i = 0; i < n; i++) { if (all[i] is List) c++; } return c; });
  add('is_string_$name', n, () { var c = 0; for (var i = 0; i < n; i++) { if (all[i] is String) c++; } return c; });
  add('is_num_$name', n, () { var c = 0; for (var i = 0; i < n; i++) { if (all[i] is num) c++; } return c; });
  add('is_int_$name', n, () { var c = 0; for (var i = 0; i < n; i++) { if (all[i] is int) c++; } return c; });
}

void main() {
  final text = jsonEncode(List.generate(300, (i) => {
        'id': i, 'name': 'name $i', 'price': i + 0.5, 'active': i.isEven,
        'tags': ['a', 'b', '$i'], 'extra': {'x': i, 'y': null},
      }));
  final List<dynamic> data = jsonDecode(text);
  final size = walk(data);
  final maps = List<Object?>.of(data);
  final literal = List<Object?>.generate(300, (i) => <String, dynamic>{'id': i, 'name': 'n$i'});
  final lists = List<Object?>.generate(300, (i) => (data[i] as Map)['tags']);
  final mixed = List<Object?>.generate(300, (i) => switch (i % 6) {
        0 => i, 1 => '$i', 2 => data[i], 3 => lists[i], 4 => i + 0.5, _ => null,
      });
  final numbers = jsonDecode(jsonEncode(List.generate(300, (i) => i))) as List<dynamic>;
  tests('maps', maps);
  tests('mixed', mixed);
  add('is_list_lists', 300, () { var c = 0; for (var i = 0; i < 300; i++) { if (lists[i] is List) c++; } return c; });
  add('as_map', 300, () { var c = 0; for (var i = 0; i < 300; i++) { c += (maps[i] as Map).length; } return c; });
  add('as_map_string', 300, () { var c = 0; for (var i = 0; i < 300; i++) { c += (maps[i] as Map<String, dynamic>).length; } return c; });
  add('as_list', 300, () { var c = 0; for (var i = 0; i < 300; i++) { c += (lists[i] as List).length; } return c; });
  add('as_string', 300, () { var c = 0; for (var i = 0; i < 300; i++) { c += ((lists[i] as List)[0] as String).length; } return c; });
  add('as_int', 300, () { var c = 0; for (var i = 0; i < 300; i++) { c += numbers[i] as int; } return c; });
  add('kinds_mixed', 300, () { var c = 0; for (var i = 0; i < 300; i++) { c += kinds(mixed[i]); } return c; });
  add('key_of_map', 300, () { var c = 0; for (var i = 0; i < 300; i++) { c += (data[i] as Map<String, dynamic>)['id'] as int; } return c; });
  add('key_of_literal', 300, () { var c = 0; for (var i = 0; i < 300; i++) { c += (literal[i] as Map<String, dynamic>)['id'] as int; } return c; });
  add('key_of_dynamic', 300, () { var c = 0; for (var i = 0; i < 300; i++) { c += data[i]['id'] as int; } return c; });
  add('index_of_dynamic', 300, () { final dynamic d = numbers; var c = 0; for (var i = 0; i < 300; i++) { c += d[i] as int; } return c; });
  add('cast_read', 900, () { var c = 0; for (var i = 0; i < 300; i++) { for (final s in (lists[i] as List).cast<String>()) { c += s.length; } } return c; });
  add('map_to_list', 900, () { var c = 0; for (var i = 0; i < 300; i++) { c += (lists[i] as List).map((e) => e as String).toList().length; } return c; });
  add('walk', size, () => walk(data));
  add('from_json', 300, () { var c = 0; for (final e in data) { c += Item.fromJson(e as Map<String, dynamic>).tags.length; } return c; });
  add('from_json_generated', 300, () { var c = 0; for (final e in data) { c += Item.generated(e as Map<String, dynamic>).tags.length; } return c; });
  add('decode_and_from_json', 300, () { var c = 0; for (final e in jsonDecode(text) as List) { c += Item.generated(e as Map<String, dynamic>).id; } return c; });
  final best = <String, double>{};
  for (var round = 0; round < 60; round++) {
    if (round == 20) best.clear();
    for (final (name, n, f) in rows) {
      final times = name.startsWith('decode') ? 3 : 60;
      final start = now();
      for (var i = 0; i < times; i++) {
        sink += f();
      }
      final time = (now() - start) * 1e6 / (n * times);
      if (time < (best[name] ?? double.infinity)) best[name] = time;
    }
  }
  best.forEach((name, time) => print('$name(RunTime): ${time.toStringAsFixed(2)} ns.'));
  print(sink > 0 ? '@@DONE' : '@@BAD');
}
