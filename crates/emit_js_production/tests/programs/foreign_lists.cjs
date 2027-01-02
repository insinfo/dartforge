const vm = require('node:vm');
globalThis.self = globalThis;
globalThis.other = source => vm.runInContext(source, vm.createContext({}));
globalThis.callBack = f => f(other('[1, 2]'));
globalThis.throwsLater = target => {
  let reads = 0;
  return new Proxy(target, {
    get(target, key, receiver) {
      const value = Reflect.get(target, key, receiver);
      if (Array.isArray(value) && ++reads === 2) throw new Error('second read');
      return value;
    },
  });
};
