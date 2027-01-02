// The host of `native_classes_lists.dart`: the one of
// `native_classes_unnamed.dart` and a document that makes elements.
'use strict';
require('./native_classes_unnamed.cjs');
class HTMLDocument {
  get currentScript() { return null; }
  createElement(name) { return new HTMLStyleElement(); }
  appendChild(node) { return node; }
}
Object.defineProperty(HTMLDocument.prototype, Symbol.toStringTag, {value: 'HTMLDocument'});
Object.defineProperty(HTMLStyleElement.prototype, 'textContent', {value: 'a { }'});
globalThis.HTMLDocument = HTMLDocument;
globalThis.document = new HTMLDocument();
