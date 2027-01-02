// A page whose objects come from windows of their own: each `querySelector` makes a new window, so no
// line of the program helps the next. `FontFaceSet` is no global of any of them.
const vm = require('node:vm');
const source = `
const tagged = (c, n) => (Object.defineProperty(c.prototype, Symbol.toStringTag, {value: n, configurable: true}), c);
const Target = tagged(class EventTarget {
  #on = [];
  addEventListener(type, f, capture) { this.#on.push([type, f, arguments.length, capture]); }
  removeEventListener() {}
  dispatchEvent(e) { for (const [type, f] of this.#on) if (type === e.type) f.call(this, e); return true; }
}, 'EventTarget');
const Event_ = tagged(class Event { constructor(type, target) { this.type = type; this.t = target; } get target() { return this.t; } }, 'Event');
const MouseEvent_ = tagged(class MouseEvent extends Event_ { get clientX() { return 7; } }, 'MouseEvent');
const NodeList_ = tagged(class NodeList {
  constructor(all) { Object.assign(this, all); Object.defineProperty(this, 'length', {value: all.length, writable: true}); }
}, 'NodeList');
const Node_ = tagged(class Node extends Target {
  constructor(name) { super(); this.name = name; this.all = []; this.reads = 0; }
  get childNodes() { this.reads++; return this.list ??= new NodeList_(this.all); }
  get firstChild() { return this.all[0] ?? null; }
  get textContent() { return this.name; }
  set textContent(v) { this.name = v; }
  append(...more) { this.all.push(...more); this.list = undefined; }
  appendChild(n) { this.append(n); return n; }
}, 'Node');
const Element_ = tagged(class Element extends Node_ {
  get classList() { return this.classes ??= new DOMTokenList_(); }
  get className() { return [...this.classList.s].join(' '); }
  get nextElementSibling() { return this.next ?? null; }
  get tagName() { return this.name.toUpperCase(); }
  getAttribute(n) { return (this.attributes ??= {})[n] ?? null; }
  setAttribute(n, v) { (this.attributes ??= {})[n] = String(v); }
  getElementsByClassName(n) { return new HTMLCollection_(new HTMLDivElement_('first'), new HTMLDivElement_('named')); }
  getClientRects() { return new DOMRectList_([new DOMRect_(3), new DOMRect_(4)]); }
}, 'Element');
const DOMTokenList_ = tagged(class DOMTokenList {
  s = new Set();
  add(...x) { x.forEach(y => this.s.add(y)); }
  contains(x) { return this.s.has(x); }
  get length() { return this.s.size; }
}, 'DOMTokenList');
const HTMLCollection_ = tagged(class HTMLCollection { constructor(first, named) { this[0] = first; this['-1'] = this['4294967295'] = named; } get length() { return 1; } }, 'HTMLCollection');
const DOMRect_ = tagged(class DOMRect { constructor(x) { this.x = x; } get left() { return this.x; } get top() { return 0; } get width() { return 1; } get height() { return 2; } }, 'DOMRect');
const DOMRectList_ = tagged(class DOMRectList { constructor(all) { Object.assign(this, all); this.length = all.length; } }, 'DOMRectList');
const HTMLElement_ = tagged(class HTMLElement extends Element_ {}, 'HTMLElement');
const SVGElement_ = tagged(class SVGElement extends Element_ {}, 'SVGElement');
const HTMLDivElement_ = tagged(class HTMLDivElement extends HTMLElement_ {}, 'HTMLDivElement');
const HTMLCanvasElement_ = tagged(class HTMLCanvasElement extends HTMLElement_ { getContext() { return new Context(); } }, 'HTMLCanvasElement');
const HTMLSlotElement_ = tagged(class HTMLSlotElement extends HTMLElement_ { assignedNodes() { return [new HTMLDivElement_('a'), new HTMLDivElement_('b')]; } }, 'HTMLSlotElement');
const ImageData_ = tagged(class ImageData { get width() { return 5; } get data() { return new Uint8ClampedArray([1, 2, 3, 4]); } }, 'ImageData');
const Context = tagged(class CanvasRenderingContext2D { getImageData() { return new ImageData_(); } }, 'CanvasRenderingContext2D');
const DataTransferItem_ = tagged(class DataTransferItem { get kind() { return 'string'; } }, 'DataTransferItem');
const DataTransferItemList_ = tagged(class DataTransferItemList { constructor() { this[0] = new DataTransferItem_(); } get length() { return 1; } }, 'DataTransferItemList');
const DataTransfer_ = tagged(class DataTransfer { get items() { return new DataTransferItemList_(); } }, 'DataTransfer');
const ClipboardEvent_ = tagged(class ClipboardEvent extends Event_ { get clipboardData() { return new DataTransfer_(); } }, 'ClipboardEvent');
const FontFaceSet_ = tagged(class FontFaceSet extends Target { check() { return true; } }, 'FontFaceSet');
function make(name) {
  if (name === 'plain') {
    const e = new Element_(name);
    e.next = new SVGElement_('circle');
    e.classList.add('a', 'b');
    e.next.setAttribute('class', 'c d');
    return e;
  }
  const e = new ({canvas: HTMLCanvasElement_, slot: HTMLSlotElement_}[name] ?? HTMLDivElement_)(name);
  for (const n of ['x', 'y', 'z']) e.append(new HTMLDivElement_(n));
  e.fire = type => e.dispatchEvent(new (type === 'paste' ? ClipboardEvent_ : MouseEvent_)(type, e));
  return e;
}
`;
const other = name => vm.runInContext(`${source}; make(${JSON.stringify(name)})`, vm.createContext({}));
globalThis.self = globalThis;
globalThis.window = globalThis;
vm.runInThisContext(`(() => {${source}
  for (const c of [Target, Event_, MouseEvent_, NodeList_, Node_, Element_, DOMTokenList_, HTMLElement_, HTMLDivElement_, HTMLCanvasElement_, HTMLSlotElement_, Context, ClipboardEvent_])
    globalThis[c.name] = c;
  globalThis.Window = tagged(class Window extends Target {}, 'Window');
  globalThis.HTMLDocument = tagged(class HTMLDocument extends Node_ {
    get fonts() { return this.faces ??= new FontFaceSet_(); }
    get currentScript() { return null; }
  }, 'HTMLDocument');
  globalThis.document = new HTMLDocument('document');
})()`);
HTMLDocument.prototype.querySelector = other;
globalThis.fire = (e, type) => e.fire(type);
Object.setPrototypeOf(globalThis, Window.prototype);
globalThis.requestAnimationFrame = f => { f(1.5); return 9; };
globalThis.cancelAnimationFrame = () => {};
