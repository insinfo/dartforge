const vm = require('node:vm');
globalThis.self = globalThis;
globalThis.other = source => vm.runInContext(source, vm.createContext({}));
const fresh = () => other('[1, 2]');
class Holder {
  get list() { return fresh(); }
  get anything() { return fresh(); }
  give() { return fresh(); }
  get giver() { return fresh; }
  get 0() { return fresh(); }
  get Array() { return other('Array'); }
  static get fixed() { return fresh(); }
}
globalThis.Holder = Holder;
Object.defineProperty(globalThis, 'made', {get: fresh});
Object.defineProperty(globalThis, 'held', {get: () => new Holder()});
globalThis.lists = () => [fresh()];
globalThis.callBack = f => { f(fresh()); };
globalThis.callBackNow = f => { f.call(fresh(), 1); };
globalThis.later = () => Promise.resolve(fresh());
globalThis.throws = () => { throw fresh(); };
globalThis.useExport = o => { o.take(fresh()); o.put = fresh(); return null; };
globalThis.giver = fresh;
let reads = 0;
globalThis.guardedReads = () => reads;
globalThis.guarded = () => {
  const list = fresh(), proto = Object.getPrototypeOf(list), constructor = proto.constructor;
  Object.defineProperty(proto, 'constructor', {get() { reads++; return constructor; }});
  return list;
};
globalThis.mixedView = () => {
  const view = other('new Uint8Array([1, 2])');
  Object.setPrototypeOf(Object.getPrototypeOf(Object.getPrototypeOf(view)), Object.prototype);
  return view;
};
