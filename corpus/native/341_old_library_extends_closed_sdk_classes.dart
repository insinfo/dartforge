// A library before 3.0 extends and implements classes that the SDK declares
// `final` or `base`: the code of the SDK runs the overriding members.
// @dart=2.19
import 'dart:collection';
import 'dart:convert';
import 'dart:typed_data';

class ShoutCodec extends AsciiCodec {
  const ShoutCodec();
  @override
  AsciiEncoder get encoder => const ShoutEncoder();
  @override
  AsciiDecoder get decoder => const WhisperDecoder();
}

class ShoutEncoder extends AsciiEncoder {
  const ShoutEncoder();
  @override
  Uint8List convert(String text, [int start = 0, int? end]) =>
      super.convert(text.toUpperCase(), start, end);
}

class WhisperDecoder extends AsciiDecoder {
  const WhisperDecoder();
  @override
  String convert(List<int> bytes, [int start = 0, int? end]) =>
      super.convert(bytes, start, end).toLowerCase();
}

class DashedJson extends JsonCodec {
  const DashedJson();
  @override
  JsonEncoder get encoder => const JsonEncoder.withIndent('-');
}

class Fixed implements Latin1Codec {
  const Fixed();
  @override
  dynamic noSuchMethod(Invocation i) => 'no member ${i.isGetter}';
  @override
  Latin1Encoder get encoder => const Latin1Encoder();
  @override
  String get name => 'fixed';
}

class SortedMap extends MapBase<String, int> implements HashMap<String, int> {
  final Map<String, int> inner = {'b': 2, 'a': 1};
  @override
  Iterable<String> get keys => inner.keys.toList()..sort();
  @override
  int? operator [](Object? key) => (inner[key] ?? 0) * 10;
  @override
  void operator []=(String key, int value) => inner[key] = value;
  @override
  int? remove(Object? key) => inner.remove(key);
  @override
  void clear() => inner.clear();
}

class Item extends LinkedListEntry<Item> {
  final int n;
  Item(this.n);
  @override
  String toString() => 'item $n';
}

class OneItem extends Iterable<Item> implements LinkedList<Item> {
  final Item item = Item(7);
  @override
  Iterator<Item> get iterator => [item].iterator;
  @override
  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

void attempt(String name, Object? Function() run) {
  try {
    print('$name: ${run()}');
  } on NoSuchMethodError {
    print('$name: NoSuchMethodError');
  } on TypeError {
    print('$name: TypeError');
  }
}

void main() {
  for (final AsciiCodec codec in const [AsciiCodec(), ShoutCodec()]) {
    print(codec.encode('Ab'));
    print(codec.decode([72, 105]));
    print(codec.fuse(base64).encode('Ab'));
    print(codec.inverted.encode([72, 105]));
  }
  for (final Encoding e in const [latin1, Fixed()]) {
    attempt(e.name, () => e.encoder.convert('é'));
  }
  print(const DashedJson().encode([1, 2]));
  print(json.encode(SortedMap()));
  print(HashMap<String, int>.of(SortedMap())['a']);
  print(LinkedHashMap<String, int>.from(SortedMap()));
  final LinkedList<Item> items = OneItem();
  attempt('first', () => items.first);
  attempt('list', () => items.toList());
  attempt('added', () {
    items.add(Item(1));
    return items.length;
  });
  final list = LinkedList<Item>()..add(Item(1));
  attempt('moved', () {
    list.addAll(items);
    return list;
  });
}
