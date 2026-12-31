// The browser classes that Node does not have, with no more than their names:
// what dart:html reads when it starts, and what the program creates.
globalThis.self = globalThis;
function define(name, base) {
  const isEvent = base === Event || (base && base.prototype instanceof Event);
  const made = { [name]: class extends (base || Object) {
    constructor() { super(...(isEvent ? ['x'] : [])); }
  } }[name];
  Object.defineProperty(made.prototype, Symbol.toStringTag, { value: name, configurable: true });
  if (!(name in globalThis)) Object.defineProperty(globalThis, name, { value: made, configurable: true, writable: true });
  return globalThis[name];
}
define('Node', EventTarget); define('Element', Node); define('HTMLElement', Element);
define('HTMLDivElement', HTMLElement); define('Text', Node); define('Document', Node);
define('HTMLDocument', Document); define('UIEvent', Event); define('MouseEvent', UIEvent);
define('KeyboardEvent', UIEvent); define('IDBDatabase', EventTarget);
for (const name of ['CSSStyleDeclaration', 'DOMTokenList', 'HTMLCollection', 'NamedNodeMap', 'NodeList',
  'Location', 'ImageData', 'AudioParam', 'WebGLProgram', 'NoClassOfDart',
  // The runtime of dart:html looks for these in the objects of an old browser.
  'Animation', 'AudioSourceNode', 'FontFaceSet', 'Geolocation', 'MemoryInfo', 'PannerNode',
  'SourceBufferList', 'SpeechRecognition']) define(name);
Object.defineProperty(HTMLElement.prototype, 'localName', { get() { return 'div'; } });
globalThis.fresh = (name) => name === 'Event' ? new Event('x') : new globalThis[name]();
