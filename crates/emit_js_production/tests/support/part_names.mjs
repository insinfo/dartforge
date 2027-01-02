// The names that the files of a program in parts use and may not find.
//
//   node part_names.mjs main.dart.js
//
// Reads the output of `dartforge-jsprod --no-minify` and the part files next
// to it. Every `L$library.name` in a file must be defined in the initial file,
// in the same file or in a part that every load of the file also brings. Code
// of the initial file that only a part can run (a member of an object, a
// branch) may also use what every load brings. Prints one line for each name
// that breaks the rule, and how many names it looked at.
import { readdirSync, readFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";

const main = process.argv[2];
const prefix = basename(main) + "_";
const files = new Map([[0, readFileSync(main, "utf8")]]);
for (const name of readdirSync(dirname(main))) {
  const part = name.startsWith(prefix) && /^(\d+)\.part\.js$/.exec(name.slice(prefix.length));
  if (part) files.set(+part[1], readFileSync(join(dirname(main), name), "utf8"));
}

/// The text with the insides of the strings and the comments blank, each
/// character in its place.
function blank(text) {
  const out = text.split("");
  const clear = (from, to) => {
    for (let i = from; i < to; i++) if (out[i] !== "\n") out[i] = " ";
  };
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (c === "/" && (text[i + 1] === "/" || text[i + 1] === "*")) {
      const line = text[i + 1] === "/";
      let end = text.indexOf(line ? "\n" : "*/", i + 2);
      end = end < 0 ? text.length : line ? end : end + 2;
      clear(i, end);
      i = end - 1;
    } else if (c === '"' || c === "'" || c === "`") {
      let end = i + 1;
      while (end < text.length && text[end] !== c) end += text[end] === "\\" ? 2 : 1;
      clear(i + 1, end);
      i = end;
    }
  }
  return out.join("");
}

/// The place after the bracket that closes the one at `at`.
function closed(code, at) {
  let depth = 0;
  for (let i = at; i < code.length; i++) {
    if ("([{".includes(code[i])) depth++;
    else if (")]}".includes(code[i]) && --depth === 0) return i + 1;
  }
  return code.length;
}

// The parts of each deferred import, from its `loadLibrary`.
const lists = new Map();
for (const text of files.values()) {
  const calls = /dart\.loadLibrary\(("(?:[^"\\]|\\.)*"), ("(?:[^"\\]|\\.)*"), "([\d,]*)"\)/g;
  for (const [, library, name, parts] of text.matchAll(calls)) {
    lists.set(library + name, parts ? parts.split(",").map(Number) : []);
  }
}
const loads = [...lists.values()].filter((l) => l.length);

const PATH = /(?<![\w$.])L\$[\w$]+(?:\.[\w$\u0080-\uffff]+)+/g;
const defined = new Map(); // path -> files
const define = (path, file) => defined.set(path, (defined.get(path) || new Set()).add(file));
const code = new Map();
for (const [file, text] of files) {
  // The program comes after the SDK in the initial file.
  const start = file ? 0 : Math.max(0, text.search(/^var L\$/m));
  const body = text.slice(start);
  const blanked = blank(body);
  code.set(file, { body, blanked });
  for (const use of blanked.matchAll(PATH)) {
    if (/^\s*=(?![=>])/.test(blanked.slice(use.index + use[0].length, use.index + use[0].length + 8))) {
      define(use[0], file);
    }
  }
  for (const group of blanked.matchAll(/dart\.(?:copyProperties|defineLazy)\((L\$[\w$.]+), \{/g)) {
    const open = group.index + group[0].length - 1;
    const end = closed(blanked, open);
    for (let i = open + 1; i < end - 1; i++) {
      const key = /^\s*(?:(?:get|set|static|async)\s+)?([\w$\u0080-\uffff]+)\s*[(:]/.exec(blanked.slice(i, end));
      if (!key) break;
      define(`${group[1]}.${key[1]}`, file);
      i += key[0].length - 1;
      while (i < end - 1 && blanked[i] !== ",") i = "([{".includes(blanked[i]) ? closed(blanked, i) : i + 1;
    }
  }
}

// The text of each class: its body, its constructors (that of a mixin is
// `[dart.mixinNew]`) and its superclass. The class that applies a mixin,
// `C$mixin0`, is a local name of its file.
const CLASS = "L\\$[\\w$]+\\.[\\w$\\u0080-\\uffff]+|(?<![\\w$.])[\\w$\\u0080-\\uffff]+\\$mixin\\d+";
const nameIn = (file, name) => (name.startsWith("L$") ? name : `${file} ${name}`);
const classes = [];
for (const [file, { blanked }] of code) {
  const heads = new RegExp(
    `(${CLASS})(?:\\[dart\\.\\w+\\])? = (?:[\\w$]+ => )?class [^{]*\\{|` +
      `\\((${CLASS})(?:\\.[\\w$]+|\\[dart\\.mixinNew\\]) = function\\([^)]*\\) \\{`,
    "g",
  );
  for (const head of blanked.matchAll(heads)) {
    const open = head.index + head[0].length - 1;
    classes.push({ file, name: nameIn(file, head[1] || head[2]), from: open, to: closed(blanked, open) });
  }
}
// The code that runs only for who names it: the static methods in the body of a
// class (a factory is `static ["new"]`) and the lazy variables of a library. A
// lazy static variable stays in the file of its class, whoever reads it.
const statics = [];
for (const { file, name, from, to } of classes) {
  const { body, blanked } = code.get(file);
  const heads = /^ *static (?:(?:get|set|async) )?\*?(?:([\w$\u0080-\uffff]+)|\["([^"]*)"\])\([^)]*\) \{/gm;
  for (const head of blanked.slice(from, to).matchAll(heads)) {
    const open = from + head.index + head[0].length - 1;
    const key = head[1] || /\["([^"]*)"\]/.exec(body.slice(from + head.index, open))[1];
    statics.push({ file, path: `${name}.${key}`, from: open, to: closed(blanked, open) });
  }
}
for (const [file, { blanked }] of code) {
  for (const group of blanked.matchAll(/dart\.defineLazy\((L\$[\w$]+), \{/g)) {
    const from = group.index + group[0].length - 1;
    const to = closed(blanked, from);
    for (const head of blanked.slice(from, to).matchAll(/^ *get ([\w$\u0080-\uffff]+)\(\) \{/gm)) {
      const open = from + head.index + head[0].length - 1;
      statics.push({ file, path: `${group[1]}.${head[1]}`, from: open, to: closed(blanked, open) });
    }
  }
}
const named = new Map();
const name = (path, file) => named.set(path, (named.get(path) || new Set()).add(file));
for (const [file, { body, blanked }] of code) {
  for (const use of blanked.matchAll(PATH)) {
    const names = use[0].split(".");
    name(names.slice(0, 2).join("."), file);
    if (names.length > 2) name(names.slice(0, 3).join("."), file);
    // The same member between brackets.
    const key = /^\["([^"]*)"\]/.exec(body.slice(use.index + use[0].length, use.index + use[0].length + 200));
    if (key) name(`${use[0]}.${key[1]}`, file);
  }
}
// Who makes an object of each class: the files with a `new`, or those of a
// class that calls its constructor.
const makers = new Map();
const constructorCalls = [];
for (const [file, { blanked }] of code) {
  const calls = new RegExp(
    `new (${CLASS})\\.|(${CLASS})(?:\\.[\\w$]+|\\[dart\\.mixinNew\\])\\.(?:call|apply)\\(this`,
    "g",
  );
  for (const made of blanked.matchAll(calls)) {
    const target = nameIn(file, made[1] || made[2]);
    if (made[1]) makers.set(target, (makers.get(target) || new Set()).add(file));
    else {
      const owner = classes.find((c) => c.file === file && c.from <= made.index && made.index < c.to);
      constructorCalls.push([owner ? owner.name : null, target, file]);
    }
  }
}
for (let grew = true; grew; ) {
  grew = false;
  for (const [owner, superclass, file] of constructorCalls) {
    const from = owner ? makers.get(owner) || [] : [file];
    const to = makers.get(superclass) || new Set();
    for (const f of from) if (!to.has(f)) (grew = true), to.add(f);
    makers.set(superclass, to);
  }
}

/// Whether every load in `of` has one of the files `where`.
const inAll = (of, where) => of.length > 0 && of.every((l) => l.some((part) => where.has(part)));
let looked = 0;
const wrong = new Set();
for (const [file, { body, blanked }] of code) {
  for (const use of blanked.matchAll(PATH)) {
    const end = use.index + use[0].length;
    const names = use[0].split(".");
    for (let length = 2; length <= names.length; length++) {
      const path = names.slice(0, length).join(".");
      const where = defined.get(path);
      // Not a member this program writes: a field, a method of a value.
      if (!where) {
        if (length === 2) wrong.add(`${file}: ${path} has no definition`);
        break;
      }
      looked++;
      if (where.has(0) || where.has(file)) continue;
      // The test of a class that may not be there.
      if (/^ \|\| \$__dfp\)/.test(blanked.slice(end, end + 12))) continue;
      const own = loads.filter((l) => l.includes(file));
      if (file && inAll(own, where)) continue;
      // Through a prefix: `(dart.checkDeferredIsLoaded("library", "prefix"), …)`.
      const before = body.slice(0, use.index).lastIndexOf("(dart.checkDeferredIsLoaded(");
      const check =
        before >= 0 && closed(blanked, before) > use.index
          ? /^\(dart\.checkDeferredIsLoaded\(("(?:[^"\\]|\\.)*"), ("(?:[^"\\]|\\.)*")\)/.exec(body.slice(before))
          : null;
      if (check && inAll([lists.get(check[1] + check[2]) || []], where)) continue;
      // A class is extended when the file loads, and tested before any load.
      if (!/\b(?:extends|instanceof) $/.test(blanked.slice(0, use.index).slice(-16))) {
        // Whether the code runs only from the files `by`, which find it. Code
        // that no file seems to run is a form this reader does not know.
        const ranBy = (by) =>
          by && by.size > 0 && !by.has(0) && [...by].every((part) => inAll(loads.filter((l) => l.includes(part)), where));
        const method = statics.find((m) => m.file === file && m.from <= use.index && use.index < m.to);
        if (method && ranBy(named.get(method.path))) continue;
        if (!file) {
          if (inAll(loads, where)) continue;
          const owner = classes.find((c) => !c.file && c.from <= use.index && use.index < c.to);
          if (owner && !method && ranBy(makers.get(owner.name))) continue;
        }
      }
      wrong.add(`${file}: ${path} is only in ${[...where].join(", ")}`);
    }
  }
}
for (const line of wrong) console.log(line);
console.log(`names ${looked} parts ${files.size - 1} wrong ${wrong.size}`);
process.exit(wrong.size ? 1 : 0);
