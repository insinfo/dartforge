import 'dart:collection';
import 'dart:convert';
import 'dart:math';

// A constant created by the program with a class of the SDK is the object that
// the SDK has: the same identity, and the same key of a constant map.

class Lower extends Converter<String, String> {
  const Lower();
  @override
  String convert(String input) => input.toLowerCase();
}

class Wrapper {
  final Object? inner;
  final String name;
  const Wrapper(this.inner, this.name);
}

// Two constructors that write the same fields in another order.
class Pair {
  final int x, y;
  final int? z;
  const Pair.forward(this.x, this.y) : z = null;
  const Pair.backward(this.y, this.x) : z = null;
  const Pair.both(int p)
      : z = null,
        y = p,
        x = p;
}

class Triple extends Pair {
  final int w;
  const Triple.first(super.x, super.y, this.w) : super.forward();
  const Triple.last(this.w, int y, int x) : super.backward(y, x);
}

class Typed<T> {
  final T value;
  final int n;
  const Typed(this.value, this.n);
  const Typed.reverse(this.n, this.value);
}

const Map<Object, String> codecs = {
  utf8: 'utf8',
  json: 'json',
  ascii: 'ascii',
  latin1: 'latin1',
};

void main() {
  final same = <String, bool>{
    'utf8': identical(utf8, const Utf8Codec()),
    'utf8, malformed': identical(utf8, const Utf8Codec(allowMalformed: true)),
    'json': identical(json, const JsonCodec()),
    'latin1': identical(latin1, const Latin1Codec()),
    'ascii': identical(ascii, const AsciiCodec()),
    'base64': identical(base64, const Base64Codec()),
    'base64Url': identical(base64Url, const Base64Codec.urlSafe()),
    'htmlEscape': identical(htmlEscape, const HtmlEscape()),
    'mode': identical(HtmlEscapeMode.unknown, const HtmlEscape().mode),
    'utf8 encoder': identical(utf8.encoder, const Utf8Encoder()),
    'utf8 decoder': identical(utf8.decoder, const Utf8Decoder()),
    'json encoder': identical(json.encoder, const JsonEncoder()),
    'json decoder': identical(json.decoder, const JsonDecoder()),
    'ascii encoder': identical(ascii.encoder, const AsciiEncoder()),
    'zero': identical(Duration.zero, const Duration()),
    'wrapper':
        identical(const Wrapper(utf8, 'a'), const Wrapper(Utf8Codec(), 'a')),
  };
  same.forEach((name, value) => print('$name: $value'));
  print(codecs[const Utf8Codec()]);
  print(codecs[const JsonCodec()]);
  print(codecs[const AsciiCodec()]);
  print(codecs[const Latin1Codec()]);
  print(codecs[const Latin1Codec(allowInvalid: true)]);

  // Two constructors of a class, of the SDK and of the program.
  const mode = HtmlEscapeMode(name: 'element', escapeLtGt: true);
  print(identical(mode, HtmlEscapeMode.element));
  print(const {HtmlEscapeMode.element: 42}[mode]);
  print(identical(
      const HtmlEscape(mode), const HtmlEscape(HtmlEscapeMode.element)));
  print(identical(const Pair.forward(1, 2), const Pair.backward(2, 1)));
  print(identical(const Pair.forward(1, 2), const Pair.backward(1, 2)));
  print(identical(const Pair.forward(3, 3), const Pair.both(3)));
  print(identical(const Triple.first(1, 2, 3), const Triple.last(3, 2, 1)));
  print(identical(const Typed<int>(1, 2), const Typed<int>.reverse(2, 1)));
  print(identical(const Typed<int>(1, 2), const Typed<num>.reverse(2, 1)));
  print(const {Pair.both(3): 'pair'}[const Pair.forward(3, 3)]);

  // Two creations with type arguments, equal and not.
  print(identical(const Point<int>(1, 2), const Point<int>(1, 2)));
  print(identical(const Point<int>(1, 2), const Point<num>(1, 2)));
  print(identical(const Point<int>(1, 2), const Point<int>(2, 1)));
  print(const Point<int>(1, 2).runtimeType);
  print(const Point(3, 4).distanceTo(const Point(0, 0)) == 5);
  final Object point = const Point<num>(1, 2);
  print('${point is Point<num>} ${point is Point<int>}');

  // They work as the objects of the SDK, also through what they inherit.
  print(const Utf8Codec().encode('ação'));
  print(const Utf8Codec(allowMalformed: true).decode([97, 255, 98]).length);
  print(const JsonCodec().fuse(const Utf8Codec()).encode([1, 'a']));
  print(const JsonEncoder.withIndent(' ').convert({'a': 1}));
  print(const Utf8Encoder().fuse(const Base64Encoder()).convert('abc'));
  print(const Lower().fuse(const HtmlEscape()).convert('<A>'));
  print(const LineSplitter().convert('a\nb'));
  print(const HtmlEscape(HtmlEscapeMode.element).convert('"<'));
  print(const Utf8Codec().runtimeType);
  print(const JsonEncoder() is Converter<Object?, String>);
  print(UnmodifiableListView(const [Duration(seconds: 1)]).first);
}
