const vm = require('node:vm');
globalThis.self = globalThis;
globalThis.other = source => vm.runInContext(source, vm.createContext({}));
globalThis.callBack = f => f(other('[1, 2]'));
