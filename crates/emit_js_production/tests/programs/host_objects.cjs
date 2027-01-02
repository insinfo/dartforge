globalThis.self = globalThis;
const vm = require('node:vm');
const frame = vm.createContext({});
globalThis.other = source => vm.runInContext(source, frame);
globalThis.alone = source => vm.runInContext(source, vm.createContext({}));
globalThis.samePrototype = (a, b) => Object.getPrototypeOf(a) === Object.getPrototypeOf(b);
globalThis.depth = o => { let n = 0; for (; o; n++) o = Object.getPrototypeOf(o); return n; };
