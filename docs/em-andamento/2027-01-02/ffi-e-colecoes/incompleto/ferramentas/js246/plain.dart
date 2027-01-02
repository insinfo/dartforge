import 'dart:convert';

int walk(Object? value) {
  if (value is Map) {
    var n = 1;
    value.forEach((_, v) => n += walk(v));
    return n;
  }
  if (value is List) return value.fold(1, (n, v) => n + walk(v));
  return 1;
}

void main() {
  final dynamic data = jsonDecode('[{"id": 1, "tags": ["a", "b"]}, 2, "x"]');
  print(walk(data));
  final first = (data as List).first as Map<String, dynamic>;
  print((first['id'] as int) + (first['tags'] as List<dynamic>).length);
  for (final v in [1, 'a', null, 1.5, true, main, (1, 2), {1: 2}, #a, [1]]) {
    print('${v is Map} ${v is Map<Object?, Object?>} ${v is Map<String, dynamic>}');
  }
}
