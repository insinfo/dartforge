// The host of `native_classes_unnamed.dart`, `native_classes_apart.dart` and
// `native_classes_given.dart`: objects whose class the programs never name.
// `Request` and `Response` are the ones of Node, which inherit from `Object`
// as in the browsers.
'use strict';
globalThis.window = globalThis;
globalThis.self = Object.create(globalThis);
self.scheduleImmediate = (f) => { Promise.resolve(null).then(f); };

const define = (type) => {
  Object.defineProperty(type.prototype, Symbol.toStringTag, {value: type.name, configurable: true});
  return globalThis[type.name] = type;
};
define(class Window { fetch(url) { return Promise.resolve(new Response(`text of ${url}`)); } });
define(class UIEvent extends Event {});
define(class MouseEvent extends UIEvent { get clientX() { return 3; } get clientY() { return 4; } });
define(class HTMLCanvasElement {});
define(class CanvasRenderingContext2D {
  drawImage(...args) { this.calls = args.length; }
  fillText(...args) { this.calls = args.length; }
  get lineWidth() { return this.calls; }
});
define(class AnimationEffect { getComputedTiming() { return {duration: 100}; } });
define(class KeyframeEffect extends AnimationEffect {});
define(class Animation { get effect() { return new KeyframeEffect(); } });
define(class StyleSheet { get disabled() { return this.off === true; } set disabled(value) { this.off = value; } });
define(class CSSRule { get cssText() { return 'a { }'; } });
define(class CSSStyleRule extends CSSRule { get selectorText() { return 'a'; } });
define(class CSSRuleList { constructor() { this[0] = new CSSStyleRule(); } get length() { return 1; } });
define(class CSSStyleSheet extends StyleSheet { get cssRules() { return new CSSRuleList(); } });
define(class HTMLStyleElement { get sheet() { return new CSSStyleSheet(); } });
globalThis.make = (kind) => {
  switch (kind) {
    case 'Request': return new Request('http://localhost/');
    case 'MouseEvent': return new MouseEvent('click');
    default: return new globalThis[kind]();
  }
};
