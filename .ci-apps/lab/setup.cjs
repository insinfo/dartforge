globalThis.self = globalThis; const vm = require('node:vm');
for (const n of ['other', 'other2']) { const c = vm.createContext({}); globalThis[n] = (s) => vm.runInContext(s, c); }
globalThis.only = +process.argv[2];
