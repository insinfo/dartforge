import 'dart:js_interop';

@JS()
external void eval(String code);

void setup() {
  eval('''globalThis.ns = {one:{two:{group:{inner:{total:2,
    count:function(){return this.total + arguments.length;},
    Box:function(){this.score=6;}}}}}};
    const Box = ns.one.two.group.inner.Box;
    Box.score = 10;
    Box.count = function(){return this.score + arguments.length;};''');
}
