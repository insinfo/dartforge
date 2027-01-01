// The host of `native_classes.dart`: interfaces without a global constructor,
// those of another frame, and the static members of three native classes.
'use strict';
const vm = require('vm');
globalThis.window = globalThis;
globalThis.self = Object.create(globalThis);
self.scheduleImmediate = (f) => { Promise.resolve(null).then(f); };

const host = (tag, parent, members) => {
  const prototype = Object.create(parent, Object.getOwnPropertyDescriptors(members));
  Object.defineProperty(prototype, Symbol.toStringTag, {value: tag, configurable: true});
  return prototype;
};
const entry = host('FileSystemEntry', Object.prototype, {get name() { return 'entry.txt'; }});
const prototypes = {
  DOMFileSystem: host('DOMFileSystem', Object.prototype, {get name() { return 'temporary'; }}),
  WebKitFileSystem: host('WebKitFileSystem', Object.prototype, {get name() { return 'old'; }}),
  FileSystemFileEntry: host('FileSystemFileEntry', entry, {get isFile() { return true; }}),
  unknown: host('SomethingElse', Object.prototype, {}),
};
// Interfaces without a global constructor, new for each object.
const writer = () => Object.create(host('FileWriter', EventTarget.prototype, {get position() { return 7; }}));
const directory = () => Object.create(host('DirectoryEntry', Object.prototype, {
  get name() { return 'root'; },
  getFile(path, options, done) { done(file()); },
}));
const files = () => Object.create(host('DOMFileSystem', Object.prototype, {
  get name() { return 'temporary'; },
  get root() { return directory(); },
}));
const file = () => Object.create(host('FileEntry', Object.prototype, {
  get filesystem() { return files(); },
  createWriter(done) { done(writer()); },
}));
const frame = vm.runInContext(`
  const define = (type, tag) => { Object.defineProperty(type.prototype, Symbol.toStringTag, {value: tag, configurable: true}); return type; };
  class Node {} define(Node, 'Node');
  class Element extends Node { get id() { return this.value ?? 'div-id'; } set id(v) { this.value = v; } getAttribute(n) { return n + '!'; } } define(Element, 'Element');
  class HTMLElement extends Element {} define(HTMLElement, 'HTMLElement');
  class HTMLDivElement extends HTMLElement {} define(HTMLDivElement, 'HTMLDivElement');
  class HTMLFutureElement extends HTMLElement {} define(HTMLFutureElement, 'HTMLFutureElement');
  class Blob {} define(Blob, 'Blob');
  ({Element, HTMLElement, HTMLDivElement, HTMLFutureElement, Blob, error: Error, string: String})`, vm.createContext({}));
globalThis.make = (kind) => {
  if (kind.startsWith('frame:')) return new frame[kind.split(':')[1]]('text');
  switch (kind) {
    case 'plain': return {name: 'plain'};
    case 'bare': return Object.create(null);
    case 'number': return new Number(42);
    case 'proxy': return new Proxy({}, {});
    case 'target': return new EventTarget();
    case 'page target': return new (class Page extends EventTarget {})();
    case 'writer': return writer();
    case 'files': return files();
    case 'file': return file();
    default: return Object.create(prototypes[kind]);
  }
};
globalThis.MediaSource = class MediaSource { static isTypeSupported(type) { return type === 'text/html'; } };
globalThis.CSS = class CSS {
  static escape(name) { return name.toUpperCase(); }
  static supports(...args) { return args.length === 1 ? args[0] === 'grid' : args[1] === 'grid'; }
};
globalThis.Notification = class Notification { static get permission() { return 'granted'; } };
