// The host of `native_classes_late.dart`: an element that says its name, and an
// interface whose constructor counts who reads it.
'use strict';
require('./native_classes_lists.cjs');
Object.defineProperty(HTMLStyleElement.prototype, 'localName', {value: 'style'});
let read = 0;
class HTMLVideoElement {}
Object.defineProperty(HTMLVideoElement.prototype, Symbol.toStringTag, {value: 'HTMLVideoElement', configurable: true});
Object.defineProperty(globalThis, 'HTMLVideoElement', {configurable: true, get() { read++; return HTMLVideoElement; }});
process.on('exit', () => console.log(`constructor read ${read}`));
