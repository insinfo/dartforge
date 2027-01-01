// The host of `native_classes_fonts.dart`: a page where `FontFaceSet` is not a
// global, as in Chrome 103; its prototype inherits the constructor of
// `EventTarget`. The other names are the ones that the runtime looks for.
'use strict';
globalThis.window = globalThis;
globalThis.self = Object.create(globalThis);
self.scheduleImmediate = (f) => { Promise.resolve(null).then(f); };
for (const name of ['NodeList', 'NamedNodeMap', 'DOMTokenList', 'HTMLCollection', 'PannerNode', 'AudioSourceNode',
  'MemoryInfo', 'Geolocation', 'Animation', 'SourceBufferList', 'SpeechRecognition']) {
  globalThis[name] ??= {[name]: class {}}[name];
}
const host = (tag, members) => {
  const prototype = Object.create(EventTarget.prototype, Object.getOwnPropertyDescriptors(members));
  Object.defineProperty(prototype, Symbol.toStringTag, {value: tag, configurable: true});
  return Object.create(prototype);
};
globalThis.document = {currentScript: null, fonts: host('FontFaceSet', {get status() { return 'loaded'; }})};
globalThis.make = (kind) => kind === 'fonts' ? document.fonts
    : kind === 'speech' ? host('SpeechSynthesis', {getVoices() { return ['a', 'b']; }})
    : new EventTarget();
