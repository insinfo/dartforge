import 'dart:js_interop';

extension type const Mark(JS value) {
  const Mark.second(Object other, JS mark) : value = mark;
  const Mark.same(JS mark) : this.second(0, mark);
  const Mark.whole() : value = const JS('Math.tan');
  static const size = Mark(JS('length'));
}

extension type const Of<T extends Object>._(T value) {
  const Of.of(this.value);
}

extension type const Two(Mark mark) implements Mark {}

typedef Alias = Mark;
typedef AliasOf = Of<JS>;
const root = 'Math';
