// [MODIFIERS=1] node fuzz.js SEED COUNT: random patterns, flags and texts; the engine against Node's own RegExp.
"use strict";
const fs = require("fs"), path = require("path");
const dartforgeRegExp = new Function(fs.readFileSync(path.join(__dirname, "../../src/regexp_engine.js"), "utf8") + ";return dartforgeRegExp")();
let seed = +process.argv[2] || 1;
const COUNT = +process.argv[3] || 100000;
const rnd = (n) => { seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0; return Math.floor(seed / 4294967296 * n); };
const pick = (a) => a[rnd(a.length)];
const CH = ["a", "b", "c", "A", "B", "x", "1", "_", " ", "\n", "\u00e9", "\u00c9", "\u017f", "s", "K", "\u212a", "\u03c3", "\u03c2", "\ud83d\ude00", "\ud83d", "\ude00", "\ud801\udc00", "\ud801\udc28", "\u2028"];
const ATOM = ["a", "b", "c", "a", "b", "x", "1", ".", ".", "\\d", "\\w", "\\W", "\\s", "\\S", "\\D", "[ab]", "[^a]", "[a-c]", "[^]", "[]", "[\\w-]", "[\\d\\-x]", "\\x61", "\\u0062", "\\n", "s", "k", "\u00e9", "\u03c3",
  "\ud83d\ude00", "\\ud83d\\ude00", "\\ud83d", "\\ude00", "[\ud83d\ude00a]", "[\\ud801\\udc00]", "\\u{1f600}", "\\p{L}", "\\P{Lu}", "\\p{Script=Greek}", "\\1", "\\2", "\\3", "\\k<n>", "\\0", "\\cA", "\\c", "\\8", "\\12", "-", "]", "}", "{", "\\-", "/", "\\/"];
const ODD = ["(", ")", "[", "\\", "*", "+", "?", "{1", "{2,1}", "(?<", "(?", "[b-a]", "[\\d-z]", "\\u", "\\x1", "\\p{Foo}", "(?<n", "(?<1>a)", "\\k", "\\k<", "[\\k]", "(?i", "(?ii:a)", "(?i-i:a)", "(?-:a)", "\\u{110000}", "\\00", "{", "a{,2}", "x{2"];
const NAMES = ["n", "m", "$", "\\u0061", "\u00e9"];
const Q = ["*", "+", "?", "*?", "+?", "??", "{2}", "{1,2}", "{0,1}?", "{2,}", "{0}", "{0,2}", "{3}"];
function pattern(d) {
  let n = 1 + rnd(3), s = "";
  while (n--) s += term(d);
  if (rnd(6) === 0) s += "|" + (rnd(4) ? pattern(d - 1) : "");
  return s;
}
function term(d) {
  const k = rnd(100);
  let a;
  if (k < 2) return pick(ODD);
  if (k < 10) return pick(["^", "$", "\\b", "\\B"]);
  if (k < 45 && d > 0) {
    const p = pattern(d - 1), g = rnd(process.env.MODIFIERS ? 14 : 13);
    if (g < 4) a = "(" + p + ")";
    else if (g < 6) a = "(?:" + p + ")";
    else if (g < 7) a = "(?=" + p + ")";
    else if (g < 8) a = "(?!" + p + ")";
    else if (g < 10) return "(?<=" + p + ")";
    else if (g < 12) return "(?<!" + p + ")";
    else if (g < 13) a = "(?<" + pick(NAMES) + ">" + p + ")";
    else a = "(?" + pick(["i", "-i", "s", "m", "ims", "i-s", "-ms"]) + ":" + p + ")";
  } else a = pick(ATOM);
  return rnd(3) === 0 ? a + pick(Q) : a;
}
function text() { let n = rnd(9), s = ""; while (n--) s += rnd(2) ? pick(CH) : pick(["a", "b", "c"]); return s; }
// Node before 24 refuses a name in two alternatives, and may not find a match
// from the middle of a surrogate pair: there, neither is compared.
const older = (test) => { try { return !test(); } catch (e) { return true; } };
const oneName = older(() => new RegExp("(?<n>a)|(?<n>b)"));
const wholePairs = older(() => { const r = /\u{1f600}/gu; r.lastIndex = 1; return r.test("\u{1f600}c"); });
const from = (r, s, i) => wholePairs && r.unicode && /^[\ud800-\udbff][\udc00-\udfff]/.test(s.slice(i - 1)) ? i + 1 : i;
const twoOfOneName = (p) => (p.match(/\(\?<[^=!>]+>/g) || []).some((x, i, l) => l.indexOf(x) !== i);
const show = (m) => m && JSON.stringify([m.index, Array.from(m, (x) => x === undefined ? null : x), m.groups ? Object.entries(m.groups).map(([k, v]) => [k, v === undefined ? null : v]) : null]);
let compared = 0, refused = 0, matched = 0, bad = 0, skipped = 0;
for (let i = 0; i < COUNT && bad < 15; i++) {
  const p = pattern(3), f = ["", "i", "m", "s", "u", "iu", "gu", "g", "y", "gy", "ims", "gimsu"][rnd(12)];
  let a, b, ea, eb;
  try { a = new RegExp(p, f); } catch (e) { ea = e; }
  try { b = dartforgeRegExp(p, f); } catch (e) { eb = e; if (!(e instanceof SyntaxError)) { bad++; console.log("CRASH", JSON.stringify(p), f, e.stack.split("\n").slice(0, 3).join("|")); continue; } }
  // V8 misses some duplicate names after an alternative with groups; the standard has them.
  if (!ea && eb && twoOfOneName(p)) { skipped++; continue; }
  if (oneName && ea && !eb && twoOfOneName(p)) { skipped++; continue; }
  if (!ea !== !eb) { bad++; console.log("SYNTAX", JSON.stringify(p), f, "node:", String(ea), "ours:", String(eb)); continue; }
  if (ea) { refused++; continue; }
  if (a.source !== b.source || a.flags !== b.flags) { bad++; console.log("SOURCE", a.source, b.source, a.flags, b.flags); continue; }
  for (let j = 0; j < 4; j++) {
    const s = text();
    const results = [a, b].map((r) => {
      const out = [];
      r.lastIndex = from(r, s, j ? 0 : seed % 4);
      for (let k = 0; k < 6; k++) { const m = r.exec(s); out.push(show(m), r.lastIndex); if (m && m[0] === "") r.lastIndex = from(r, s, r.lastIndex + 1); if (!m || !(r.global || r.sticky)) break; }
      r.lastIndex = 0;
      out.push(s.replace(r, "<$&$1>"), s.replace(r, (...x) => "{" + JSON.stringify(x.slice(0, 2)) + "}"));
      r.lastIndex = 0;
      out.push(s.split(r), s.split(r, 2), s.search(r), r.test(s));
      return JSON.stringify(out);
    });
    compared++;
    if (results[0].length > 60) matched++;
    if (results[0] !== results[1]) { bad++; console.log("RESULT", JSON.stringify(p), f, JSON.stringify(s), "\n  node", results[0], "\n  ours", results[1]); break; }
  }
}
console.log({ node: process.version, compared, refused, skipped, matched, bad, seed });
process.exit(bad ? 1 : 0);
