// prelude.cjs: the shape of the native classes of a browser that node does not have.
globalThis.self = globalThis;
function make(name, base) {
  const c = { [name]: class extends (base || Object) { constructor() { super(...(base === Event || (base && base.prototype instanceof Event) ? ['x'] : [])); } } }[name];
  Object.defineProperty(c.prototype, Symbol.toStringTag, { value: name, configurable: true });
  if (!(name in globalThis)) Object.defineProperty(globalThis, name, { value: c, configurable: true, writable: true });
  return globalThis[name];
}
make('Node', EventTarget); make('Element', Node); make('HTMLElement', Element); make('HTMLDivElement', HTMLElement); make('HTMLUnknownThing', HTMLElement); make('Text', Node); make('Document', Node); make('HTMLDocument', Document);
make('UIEvent', Event); make('MouseEvent', UIEvent); make('KeyboardEvent', UIEvent); make('Storage'); make('CSSStyleDeclaration'); make('DOMTokenList'); make('NodeList'); make('Location'); make('File', Blob); make('ImageData'); make('IDBDatabase', EventTarget); make('SVGElement', Element); make('AudioParam'); make('WebGLProgram'); make('FutureNative');
Object.defineProperty(HTMLElement.prototype, 'localName', { get() { return 'div'; }, configurable: true });
globalThis.fresh = (name) => name === 'Event' ? new Event('x') : name === 'null-prototype' ? Object.assign(Object.create({ toString() { return 'own text'; } })) : new globalThis[name]();
