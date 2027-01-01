globalThis.self = globalThis;
class Window extends EventTarget { get [Symbol.toStringTag]() { return 'Window'; } }
globalThis.Window = Window;
globalThis.window = new Window();
class HTMLSlotElement extends EventTarget { get [Symbol.toStringTag]() { return 'HTMLSlotElement'; } }
class HTMLDocument extends EventTarget { get [Symbol.toStringTag]() { return 'HTMLDocument'; } }
Object.assign(globalThis, {HTMLSlotElement, HTMLDocument, document: new HTMLDocument()}); document.scripts = []; document.currentScript = null;
HTMLSlotElement.prototype.assignedNodes = () => require('node:vm').runInNewContext('[1]');
HTMLDocument.prototype.querySelector = () => new HTMLSlotElement();
setTimeout(() => window.dispatchEvent(new CustomEvent('made', {
  detail: new Proxy(new (class Mine {})(), {get: () => 1}),
})));
globalThis.other = () => require('node:vm').runInNewContext('[1]');
{ const there = require('node:vm').createContext({});
  require('node:vm').runInContext(`const tag = (c, n) => (Object.defineProperty(c.prototype, Symbol.toStringTag, {get() { return n; }}), c);
globalThis.ImageData = tag(class ImageData { get width() { return 3; } get data() { return new Uint8ClampedArray(4); } }, 'ImageData');
globalThis.CanvasRenderingContext2D = tag(class CanvasRenderingContext2D { getImageData() { return new ImageData(); } }, 'CanvasRenderingContext2D');
globalThis.HTMLCanvasElement = tag(class HTMLCanvasElement { getContext() { return new CanvasRenderingContext2D(); } }, 'HTMLCanvasElement');`, there);
  const slot = HTMLDocument.prototype.querySelector; HTMLDocument.prototype.querySelector = s => s === 'canvas' ? new there.HTMLCanvasElement() : slot(s);
  Object.assign(globalThis, {ImageData: there.ImageData && class ImageData {}, CanvasRenderingContext2D: class CanvasRenderingContext2D {}, HTMLCanvasElement: class HTMLCanvasElement {}}); }
