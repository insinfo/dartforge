// The result of an external member whose type is an open type parameter is
// checked against the argument of the use; one that resolves to `JSAny?`,
// which is `Object?`, is not.
import 'dart:js_interop';
import 'dart:js_interop_unsafe';

extension type Wrap<T extends JSAny?>(T value) {}

extension type Source<T extends JSAny?>(JSObject _) implements JSObject {
  external T get plain;
  external T? get nullable;
  external Wrap<T> get wrapped;
}

T readPlain<T extends JSAny?>(Source<T> source) => source.plain;
T? readNullable<T extends JSAny?>(Source<T> source) => source.nullable;
Wrap<T> readWrapped<T extends JSAny?>(Source<T> source) => source.wrapped;

String attempt(Object? Function() body) {
  try {
    return '${body()}';
  } on TypeError {
    return 'type error';
  }
}

void main() {
  for (final value in [5.toJS, 'text'.toJS, null]) {
    final object = JSObject();
    for (final name in ['plain', 'nullable', 'wrapped']) {
      object[name] = value;
    }
    final words = Source<JSString>(object), all = Source<JSAny?>(object);
    print([
      attempt(() => readPlain<JSString>(words)),
      attempt(() => readNullable<JSString>(words)),
      attempt(() => readWrapped<JSString>(words)),
    ]);
    print([
      attempt(() => readPlain<JSAny?>(all)),
      attempt(() => readNullable<JSAny?>(all)),
      attempt(() => readWrapped<JSAny?>(all)),
    ]);
    print([
      attempt(() => all.plain),
      attempt(() => all.nullable),
      attempt(() => all.wrapped),
    ]);
  }
}
