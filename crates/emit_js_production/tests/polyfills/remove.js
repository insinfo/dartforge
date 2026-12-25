// Takes the functions of `src/polyfills.rs` away from the engine, and puts
// the two defects of Safari before 12 in, so that the definitions run.
"use strict";
{
  const typed = Object.getPrototypeOf(Int8Array.prototype);
  for (const [o, n] of [
    [Array.prototype, "at"], [String.prototype, "at"], [typed, "at"], [Array.prototype, "flat"],
    [Array.prototype, "flatMap"], [Object, "fromEntries"], [Promise.prototype, "finally"],
    [String.prototype, "trimStart"], [String.prototype, "trimEnd"], [globalThis, "queueMicrotask"],
  ]) if (!(delete o[n]) || n in o) throw new Error("still there: " + n);
  const { round } = Math, { trim } = String.prototype;
  Math.round = function (x) { x = +x; return x === 0.49999999999999994 ? 1 : round(x); };
  String.prototype.trim = function () { return trim.call(this).replace(/^[\s\u180e]+|[\s\u180e]+$/g, ""); };
}
