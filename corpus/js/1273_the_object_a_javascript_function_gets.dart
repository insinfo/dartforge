// diverge-ddc: the DDC gives the owner of the member to the function as `this`, and the VM has no `dart:js_interop`.
// prod-follows-dart2js: the official tools differ in who is `this`.
// JS347: which object a function of JavaScript that Dart holds gets as `this` in
// development: the one the member was read from, also when the getter or an
// argument changes the variable that had it. A field promoted by a test and the
// `call` of a function give none.
@JS()
library more;

import 'dart:js_interop';

@JS('Function')
external JSFunction make(String parameters, String body);

final Object raw = make('a', '"use strict"; return this;');
final any = raw as Function;
final dynamic dyn = raw;

class H {
  void Function()? change;
  final Object? _private = raw;
  Function get f {
    change?.call();
    return any;
  }

  dynamic d = dyn;
  Object? promoted() => _private is Function ? _private() : 'no';
  Object? promotedArgument() => _private is Function ? _private(1) : 'no';
}

extension E on H {
  Object? inExtension() => f();
  Object? inExtensionArgument() => f(1);
  Object? inExtensionThis() => this.f();
  Object? inExtensionDynamic() => d(1);
}

extension type T(H h) {
  Object? inType() => h.f();
}

class Box<F extends Function> {
  final F f;
  Box(this.f);
  Object? call_() => f();
  Object? argument() => f(1);
}

class Typed<F extends Object? Function()> {
  final F f;
  Typed(this.f);
  Object? call_() => f();
}

mixin M {
  Function get m => any;
  Object? inMixin() => m();
}

class W with M {}

H next(H h) => h;

void main() {
  final a = H(), b = H();
  void who(String label, Object? r, [Object? owner]) => print(
      '$label: ${r == null ? 'none' : identical(r, owner ?? a) ? 'owner' : identical(r, b) ? 'changed' : 'other'}');
  H h = a;
  a.change = () => h = b;
  who('getter changes the variable', h.f());
  h = a;
  who('getter changes the variable, argument', h.f(1));
  h = a;
  who('argument changes the variable', h.f(h = b));
  h = a;
  who('call result', next(h).f());
  a.change = null;
  h = a;
  who('in an extension', a.inExtension());
  who('in an extension, argument', a.inExtensionArgument());
  who('in an extension, this', a.inExtensionThis());
  who('in an extension, dynamic', a.inExtensionDynamic());
  who('in an extension type', T(a).inType());
  final box = Box<Function>(any);
  who('bound', box.f(), box);
  who('bound, inside', box.call_(), box);
  who('bound, argument', box.argument(), box);
  final typed = Typed(raw as Object? Function());
  who('typed bound', typed.f(), typed);
  who('typed bound, inside', typed.call_(), typed);
  who('promoted', a.promoted());
  who('promoted, argument', a.promotedArgument());
  final w = W();
  who('mixin', w.inMixin(), w);
  who('apply', Function.apply(a.f, []));
  who('call', a.f.call());
  who('call of dynamic', a.d.call(1));
  H? n = a;
  who('null aware', n?.f(1));
  who('cascade', (a..d(1)).d());
}
