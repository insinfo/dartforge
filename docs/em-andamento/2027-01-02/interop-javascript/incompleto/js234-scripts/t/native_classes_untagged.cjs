// The host of `native_classes_late.dart` in a browser that does not put the tags on
// its prototypes (Firefox before 78).
'use strict';
const define = Object.defineProperty;
Object.defineProperty = (object, name, value) =>
  name === Symbol.toStringTag ? object : define(object, name, value);
require('./native_classes_late.cjs');
Object.defineProperty = define;
globalThis.EventTarget = class EventTarget {};
