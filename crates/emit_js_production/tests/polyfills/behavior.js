// Prints what the functions of `src/polyfills.rs` do, one line per check: the
// output is the same with the engine's own and with ours.
"use strict";
{
  const out = typeof print === "function" ? print : console.log;
  const show = (x) => Object.is(x, -0) ? "-0" : typeof x === "string" ? JSON.stringify(x).replace(/[\u007f-\uffff]/g, (c) => "\\u" + c.charCodeAt(0).toString(16)) :
    Array.isArray(x) ? "[" + Array.from(x, show).join(",") + "]" : typeof x === "symbol" ? "symbol" : typeof x === "function" ? "function" :
    x && typeof x === "object" ? "{" + Object.getOwnPropertyNames(x).map((k) => k + ":" + show(x[k])).join(",") + "}" : String(x);
  const check = (name, f) => {
    let r;
    try { r = show(f()); } catch (e) { r = "throws " + e.constructor.name; }
    out(name + " = " + r);
  };
  const typed = Object.getPrototypeOf(Int8Array.prototype);
  const descriptor = (o, n) => {
    const d = Object.getOwnPropertyDescriptor(o, n);
    return [d.writable, d.enumerable, d.configurable, typeof d.value, d.value.length, d.value.name];
  };
  for (const [name, o, n] of [
    ["Array", Array.prototype, "at"], ["String", String.prototype, "at"], ["typed", typed, "at"], ["Array", Array.prototype, "flat"],
    ["Array", Array.prototype, "flatMap"], ["Object", Object, "fromEntries"], ["Promise", Promise.prototype, "finally"],
    ["String", String.prototype, "trimStart"], ["String", String.prototype, "trimEnd"], ["String", String.prototype, "trim"], ["Math", Math, "round"],
  ]) {
    check(name + "." + n, () => descriptor(o, n));
    check("new " + name + "." + n, () => new o[n]());
  }
  check("Symbol.asyncIterator", () => { const d = Object.getOwnPropertyDescriptor(Symbol, "asyncIterator"); return [d.writable, d.enumerable, d.configurable, typeof d.value, String(d.value)]; });

  // at
  const indices = [0, 1, 2, 3, -1, -3, -4, 1.9, -1.9, -0.5, "1", "x", undefined, null, NaN, Infinity, -Infinity, true, { valueOf: () => 1 }, Symbol()];
  for (const i of indices) {
    check("[].at " + show(i), () => ["a", "b", "c"].at(i));
    check("''.at " + show(i), () => "a\ud83d\ude00".at(i));
    check("typed.at " + show(i), () => new Uint8Array([7, 8, 9]).at(i));
  }
  for (const o of [undefined, null, 5, "xyz", { length: 2, 0: "p", 1: "q" }, { length: -1 }, { length: "1", 0: "z" }, { length: Infinity }, { get length() { throw new RangeError(); } }, Symbol(), [,]]) {
    check("Array.at on " + typeof o, () => Array.prototype.at.call(o, -1));
    check("String.at on " + typeof o, () => String.prototype.at.call(o, 0));
    check("typed.at on " + typeof o, () => typed.at.call(o, 0));
  }
  check("at order", () => { const l = []; Array.prototype.at.call({ get length() { l.push("length"); return 3; }, get 1() { l.push("1"); return 0; } }, { valueOf() { l.push("index"); return 1; } }); return l; });

  // flat and flatMap
  const nested = [1, [2, [3, [4, [5]]]], , [, 6]];
  for (const d of [undefined, 0, 1, 2, -1, Infinity, "2", NaN, null, 1.7]) check("flat " + show(d), () => nested.flat(d));
  check("flat()", () => nested.flat());
  check("flat holes", () => Object.keys([1, , [2, , 3]].flat()));
  check("flat like", () => Array.prototype.flat.call({ length: 3, 0: 1, 2: [2] }));
  check("flat string", () => Array.prototype.flat.call("ab"));
  check("flat null", () => Array.prototype.flat.call(null));
  check("flat symbol", () => [1].flat(Symbol()));
  class Sub extends Array {}
  check("flat species", () => { const r = Sub.from([[1], 2]).flat(); return [r instanceof Sub, r.length]; });
  for (const c of [undefined, null, 3, {}, { [Symbol.species]: null }, { [Symbol.species]: undefined }, { [Symbol.species]: 1 }, { [Symbol.species]: function (n) { this.n = n; } }])
    check("flat constructor " + show(c), () => { const a = [[1], 2]; a.constructor = c; return a.flat(); });
  check("flatMap", () => [1, 2, 3].flatMap((x, i, a) => [x, [i], a.length]));
  check("flatMap scalar", () => [1, , 2].flatMap((x) => x * 2));
  check("flatMap this", () => [1].flatMap(function () { return this.v; }, { v: [9] }));
  check("flatMap no function", () => [].flatMap());
  check("flatMap order", () => { const l = []; try { Array.prototype.flatMap.call({ get length() { l.push("length"); return 0; } }, 1); } catch (e) { l.push(e.constructor.name); } return l; });

  // fromEntries
  check("fromEntries", () => Object.fromEntries([["a", 1], ["b", 2], ["a", 3], [1, 4]]));
  check("fromEntries map", () => Object.fromEntries(new Map([["x", [1]]])));
  check("fromEntries __proto__", () => { const r = Object.fromEntries([["__proto__", 1]]); return [Object.getOwnPropertyNames(r), Object.getPrototypeOf(r) === Object.prototype]; });
  check("fromEntries symbol", () => { const s = Symbol(); return Object.fromEntries([[s, 8]])[s]; });
  for (const v of [undefined, null, 1, [1], ["ab"], [null], "ab", {}]) check("fromEntries " + show(v), () => Object.fromEntries(v));
  check("fromEntries closes", () => { const l = []; try { Object.fromEntries({ [Symbol.iterator]: () => ({ next: () => ({ value: 1, done: false }), return() { l.push("closed"); return {}; } }) }); } catch (e) { l.push(e.constructor.name); } return l; });
  check("fromEntries order", () => { const l = []; Object.fromEntries([{ get 0() { l.push(0); return { toString() { l.push("key"); return "k"; } }; }, get 1() { l.push(1); } }]); return l; });

  // trim, trimStart, trimEnd
  const spaces = [];
  for (let c = 0; c < 0x10000; c++) {
    const s = String.fromCharCode(c);
    const r = [(s + "a").trimStart(), ("a" + s).trimEnd(), (s + "a" + s).trim()].map((x) => x.length);
    if (r.join() !== "2,2,3") spaces.push(c.toString(16) + ":" + r.join(""));
  }
  check("spaces", () => spaces);
  for (const s of ["", " ", " \n ", " a b ", "\ufeffa\u00a0", "\u180ea\u180e", "\u0085a\u0085", "a", "a  b"]) {
    check("trimStart " + show(s), () => s.trimStart());
    check("trimEnd " + show(s), () => s.trimEnd());
    check("trim " + show(s), () => s.trim());
  }
  for (const v of [undefined, null, 5, [" x "], Symbol(), { toString: () => " t " }]) for (const n of ["trimStart", "trimEnd", "trim"])
    check(n + " on " + typeof v, () => String.prototype[n].call(v));

  // Math.round
  const e = Number.EPSILON, p52 = Math.pow(2, 52), p53 = Math.pow(2, 53);
  const values = [0, 0.5, 0.49999999999999994, 0.5 + e / 2, 0.5 - e, 1 - e / 2, 1.5, 2.5, 1.5 - e, 1.4999999999999998, 5e-324, 1e-17, 0.1, 2.4, 2.6, 1e15 + 0.5, p52 / 2 - 0.5, p52 / 2 + 0.5, p52 - 1.5,
    p52 - 1, p52 - 0.5, p52, p52 + 1, p53 - 1, p53, p53 + 2, 1e300, Number.MAX_VALUE, Infinity];
  for (const v of values) { check("round " + v, () => Math.round(v)); check("round " + -v, () => Math.round(-v)); }
  check("round NaN", () => Math.round(NaN));
  check("round nothing", () => Math.round());
  check("round null", () => Math.round(null));
  check("round '2.5'", () => Math.round("2.5"));
  check("round symbol", () => Math.round(Symbol()));
  // A deterministic walk over the exponents that have a fraction.
  let seed = 12345, sum = 0;
  const next = () => (seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648;
  for (let i = 0; i < 200000; i++) {
    const x = (next() - 0.5) * Math.pow(2, Math.floor(next() * 60) - 5);
    const r = Math.round(x), f = Math.floor(x), want = x - f === 0 ? x : Math.abs(x) < 0.5 ? 0 : x - f < 0.5 ? f : f + 1;
    if (r !== want) sum++;
  }
  check("round walk", () => sum);

  // finally and queueMicrotask: the order of the turns.
  const log = [];
  const note = (x) => () => { log.push(x); };
  const micro = globalThis.queueMicrotask;
  check("queueMicrotask no function", () => micro(1));
  check("queueMicrotask", () => micro(note("micro")));
  Promise.resolve(1).finally(note("f1")).then((v) => log.push("v" + v));
  Promise.reject(2).finally(note("f2")).catch((v) => log.push("c" + v));
  Promise.resolve(3).finally(() => { throw 4; }).catch((v) => log.push("t" + v));
  Promise.resolve(5).finally(() => Promise.reject(6)).catch((v) => log.push("r" + v));
  Promise.resolve(7).finally(() => 8).then((v) => log.push("v" + v));
  Promise.resolve(9).finally(undefined).then((v) => log.push("u" + v));
  Promise.resolve().then(note("t1")).then(note("t2")).then(note("t3")).then(note("t4")).then(note("t5")).then(note("t6"));
  class P extends Promise {}
  check("finally species", () => P.resolve(1).finally(note("p")) instanceof P);
  check("finally on object", () => Promise.prototype.finally.call({ then: (a, b) => [a === b, typeof a], constructor: undefined }, 1));
  check("finally on number", () => Promise.prototype.finally.call(1, () => 1));
  let end = Promise.resolve();
  for (let i = 0; i < 30; i++) end = end.then(() => {});
  end.then(() => { out("turns = " + log.join(" ")); out("end"); });
}
