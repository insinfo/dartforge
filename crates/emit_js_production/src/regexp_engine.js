// The regular expressions that a browser of `--legacy-browsers` refuses
// (lookbehind; also named groups, `dotAll` and modifiers where they are
// missing): the counterpart of `crates/runtime/src/regexp.rs`.
//
// ECMA-262 §22.2 with Annex B, by backtracking over UTF-16 code units (code
// points under `u`) with a stack of its own, so that the length of the text
// is not limited by the stack of the engine. What a single character matches
// (a class, `\d`, `\p{…}`, a letter under `i`) is asked from the browser's
// `RegExp`, once for each character: no Unicode table is needed.
//
// `dartforgeRegExp(source, flags)` answers an object with the interface of a
// `RegExp`: the algorithm of `RegExp.prototype` that `replace` reaches through
// `Symbol.replace` is generic and only uses `exec`, `flags` and `lastIndex`.
// The one of `split` would copy the expression with the `y` flag and try it at
// each position; ours searches.
var dartforgeRegExp = (function () {
  "use strict";

  // The instructions: the operation, then its operands.
  var FORWARD = 0, BACKWARD = 1, SPLIT = 2, JUMP = 3, SAVE = 4, CLEAR = 5, SET = 6, LOOP = 7, NEXT = 8, START = 9,
    END = 10, WORD = 11, BACK = 12, LOOK = 13, LOOK_END = 14, NOT = 15, NOT_END = 16, STAR = 17, MATCH = 18;

  function isHigh(c) { return c >= 0xd800 && c < 0xdc00; }
  function isLow(c) { return c >= 0xdc00 && c < 0xe000; }
  function isBreak(c) { return c === 10 || c === 13 || c === 0x2028 || c === 0x2029; }
  function isWord(c) { return c < 128 && /\w/.test(String.fromCharCode(c)); }
  // Under `iu`, the two characters that fold into ASCII letters.
  function isWordFolded(c) { return isWord(c) || c === 0x17f || c === 0x212a; }
  function all() { return true; }
  function notBreak(c) { return !isBreak(c); }

  // The program of a pattern. The properties that start with `_` are ours and
  // are renamed when the file is written.
  function compile(source, unicode, ignoreCase, multiline, dotAll) {
    var at = 0, groups = 0, names = [], total, named, folded = {}, references = [], open = [];

    // Without a message: the caller reports the one of the browser.
    function fail() { throw new SyntaxError(source); }
    function eat(text) { return source.startsWith(text, at) ? (at += text.length, true) : false; }
    function digits() {
      var from = at;
      while (source[at] >= "0" && source[at] <= "9") at++;
      return source.slice(from, at);
    }

    // Counts the groups ahead: `\2` and `\k` depend on the whole pattern.
    function scan() {
      var inClass = false;
      total = 0;
      named = unicode;
      for (var i = 0; i < source.length; i++) {
        var c = source[i];
        if (c === "\\") i++;
        else if (inClass) inClass = c !== "]";
        else if (c === "[") inClass = true;
        else if (c === "(") {
          if (source[i + 1] !== "?") total++;
          else if (source[i + 2] === "<" && source[i + 3] !== "=" && source[i + 3] !== "!") {
            total++;
            named = true;
          }
        }
      }
    }

    // The characters that `text`, a pattern of one character, matches.
    function matcher(text) {
      var regexp = new RegExp("^" + text + "$", (ignoreCase ? "i" : "") + (unicode ? "u" : "")), known = [];
      return function (c) {
        var r = known[c];
        return r === void 0 ? known[c] = regexp.test(String.fromCodePoint(c)) : r;
      };
    }
    // The characters equal to `c` without case.
    function fold(c) {
      return folded[c] || (folded[c] = matcher(unicode ? "\\u{" + c.toString(16) + "}" : "\\u" + ("000" + c.toString(16)).slice(-4)));
    }
    function character(c) { return { _type: "char", _test: ignoreCase ? fold(c) : c }; }

    function hex(length) {
      var text = source.substr(at, length);
      if (text.length !== length || /[^\da-f]/i.test(text)) return -1;
      at += length;
      return parseInt(text, 16);
    }
    // What follows `\u`, or -1 with nothing consumed.
    function unicodeEscape(braces, pairs) {
      var from = at, c;
      if (braces && eat("{")) {
        var end = source.indexOf("}", at), text = source.slice(at, end);
        if (end > at && !/[^\da-f]/i.test(text) && (c = parseInt(text, 16)) <= 0x10ffff) {
          at = end + 1;
          return c;
        }
        at = from;
        return -1;
      }
      c = hex(4);
      if (pairs && isHigh(c)) {
        from = at;
        var low = eat("\\u") ? hex(4) : -1;
        if (isLow(low)) return (c - 0xd800) * 0x400 + low - 0xdc00 + 0x10000;
        at = from;
      }
      return c;
    }

    // Not a literal: a browser without `\p{…}` would refuse the whole file.
    function nameCharacter(before) {
      try {
        return new RegExp(before ? "[$_\\u200c\\u200d\\p{ID_Continue}]" : "[$_\\p{ID_Start}]", "u");
      } catch (e) {
        return before ? /[$\w\u200c\u200d\u00aa-\u{10ffff}]/u : /[$A-Z_a-z\u00aa-\u{10ffff}]/u;
      }
    }
    function groupName() {
      var name = "";
      while (!eat(">")) {
        if (at >= source.length) fail();
        var c;
        if (eat("\\")) c = eat("u") ? unicodeEscape(true, true) : -1;
        else {
          c = source.codePointAt(at);
          at += c > 0xffff ? 2 : 1;
        }
        if (c < 0) fail();
        var x = String.fromCodePoint(c);
        if (!nameCharacter(name).test(x)) fail();
        name += x;
      }
      if (!name) fail();
      return name;
    }

    // Each parser function adds to `scope` the names it declares: a name is
    // declared twice only in different alternatives.
    function declare(scope, name) {
      if (scope.indexOf(name) >= 0) fail();
      scope.push(name);
    }

    function disjunction(scope) {
      var options = [], declared = [];
      do {
        var own = [], items = [];
        while (at < source.length && source[at] !== "|" && source[at] !== ")") items.push(term(own));
        options.push({ _type: "sequence", _items: items });
        declared = declared.concat(own.filter(function (n) { return declared.indexOf(n) < 0; }));
      } while (eat("|"));
      declared.forEach(function (n) { declare(scope, n); });
      return options.length === 1 ? options[0] : { _type: "choice", _items: options };
    }
    function body(scope) {
      var node = disjunction(scope);
      if (!eat(")")) fail();
      return node;
    }
    // `name` is undefined for a group without one.
    function capture(scope, name) {
      var index = ++groups;
      open.push(index, "<" + name);
      var node = { _type: "group", _index: index, _body: body(scope) };
      open.length -= 2;
      return node;
    }
    // A reference inside its own group: nothing has been captured yet.
    function refer(node, key) {
      return open.indexOf(key) < 0 ? node : { _type: "sequence", _items: [] };
    }

    function group(scope) {
      if (!eat("(?")) {
        at++;
        return capture(scope);
      }
      if (eat(":")) return body(scope);
      var from = at;
      if (eat("<=") || eat("<!") || eat("=") || eat("!")) {
        var behind = source[from] === "<";
        return { _type: "look", _behind: behind, _negative: source[at - 1] === "!", _body: body(scope), _fixed: behind || unicode };
      }
      if (eat("<")) {
        var name = groupName();
        declare(scope, name);
        names.push([name, groups + 1]);
        return capture(scope, name);
      }
      // `(?ims-ims:…)`.
      var options = /^([ims]*)(-?)([ims]*):/.exec(source.slice(at));
      if (!options || !(options[1] || options[3]) || /(.).*\1/.test(options[1] + options[3])) fail();
      at += options[0].length;
      var saved = [ignoreCase, multiline, dotAll];
      var pick = function (flag, now) { return options[1].indexOf(flag) >= 0 || options[3].indexOf(flag) < 0 && now; };
      ignoreCase = pick("i", ignoreCase);
      multiline = pick("m", multiline);
      dotAll = pick("s", dotAll);
      var node = body(scope);
      ignoreCase = saved[0];
      multiline = saved[1];
      dotAll = saved[2];
      return node;
    }

    function term(scope) {
      var from = at, before = groups, c = source[at], node;
      if (eat("^")) return { _type: "start", _multiline: multiline };
      if (eat("$")) return { _type: "end", _multiline: multiline };
      if (eat("\\b") || eat("\\B")) return { _type: "word", _negative: source[at - 1] === "B", _test: ignoreCase && unicode ? isWordFolded : isWord };
      if (c === "(") {
        node = group(scope);
        if (node._fixed) return node;
      } else if (eat(".")) node = { _type: "char", _test: dotAll ? all : notBreak };
      else if (eat("[")) {
        while (source[at] !== "]") {
          if (at >= source.length) fail();
          if (eat("\\") && source[at] === "k" && named) fail();
          at++;
        }
        at++;
        node = { _type: "char", _test: matcher(source.slice(from, at)) };
      } else if (eat("\\")) node = escape();
      else {
        if ("*+?".indexOf(c) >= 0 || c === "{" && (unicode || interval())) fail();
        if (unicode && (c === "]" || c === "}")) fail();
        c = unicode ? source.codePointAt(at) : source.charCodeAt(at);
        at += c > 0xffff ? 2 : 1;
        node = character(c);
      }
      var min = 0, max = Infinity;
      if (eat("+")) min = 1;
      else if (eat("?")) max = 1;
      else if (!eat("*")) {
        if (source[at] !== "{") return node;
        var range = interval();
        if (!range) return unicode ? fail() : node;
        min = range[0];
        max = range[1];
        if (min > max) fail();
      }
      return { _type: "repeat", _body: node, _min: min, _max: max, _lazy: eat("?"), _from: 2 * before + 2, _to: 2 * groups + 2 };
    }

    // `{n}`, `{n,}`, `{n,m}`; anything else consumes nothing.
    function interval() {
      var from = at, limit = function (text) { return text < 2147483647 ? +text : Infinity; };
      at++;
      var min = digits(), max = min;
      if (min && eat(",")) max = digits() || Infinity;
      if (min && eat("}")) return [limit(min), limit(max)];
      at = from;
      return null;
    }

    function escape() {
      var from = at - 1, c = source[at], code;
      if (c === void 0) fail();
      if (c >= "1" && c <= "9") {
        var n = +digits();
        if (n <= total) return refer({ _type: "back", _groups: [n], _fold: ignoreCase && fold }, n);
        if (unicode) fail();
        at = from + 1;
      }
      if (c === "k" && named) {
        at++;
        if (!eat("<")) fail();
        var node = { _type: "back", _name: groupName(), _fold: ignoreCase && fold };
        references.push(node);
        return refer(node, "<" + node._name);
      }
      if ("dDwWsS".indexOf(c) >= 0) {
        at++;
        return { _type: "char", _test: matcher("\\" + c) };
      }
      if (unicode && (c === "p" || c === "P")) {
        var end = source.indexOf("}", at);
        if (source[at + 1] !== "{" || end < 0) fail();
        at = end + 1;
        return { _type: "char", _test: matcher(source.slice(from, at)) };
      }
      if (c >= "0" && c <= "7") {
        if (unicode) {
          at++;
          if (c !== "0" || digits()) fail();
          return character(0);
        }
        var octal = /^(?:[0-3][0-7]{0,2}|[4-7][0-7]?)/.exec(source.slice(at, at + 3))[0];
        at += octal.length;
        return character(parseInt(octal, 8));
      }
      at++;
      code = "tnvfr".indexOf(c);
      if (code >= 0) return character(code + 9);
      if (c === "c") {
        if (/[a-z]/i.test(source[at] || "")) return character(source.charCodeAt(at++) % 32);
        if (unicode) fail();
        // The backslash stands for itself and the `c` is read again.
        at--;
        return character(92);
      }
      if (c === "x" || c === "u") {
        code = c === "x" ? hex(2) : unicodeEscape(unicode, unicode);
        if (code >= 0) return character(code);
        if (unicode) fail();
      }
      if (unicode && "^$\\.*+?()[]{}|/".indexOf(c) < 0) fail();
      return character(c.charCodeAt(0));
    }

    var code = [], registers;
    function flush(nodes, behind) {
      nodes.forEach(function (node) { emit(node, behind); });
      return [];
    }
    function emit(node, behind) {
      var a, b, c;
      switch (node._type) {
        case "char":
          code.push(behind ? BACKWARD : FORWARD, node._test);
          break;
        case "sequence":
          // Side by side, assertions hold in any order: the ones that look
          // at one place go before a lookaround, which may read the whole text.
          for (a = [], b = 0; b < node._items.length; b++) {
            c = node._items[behind ? node._items.length - 1 - b : b];
            if (c._type === "look") a.push(c);
            else {
              if (["start", "end", "word"].indexOf(c._type) < 0) a = flush(a, behind);
              emit(c, behind);
            }
          }
          flush(a, behind);
          break;
        case "choice":
          var exits = [];
          node._items.forEach(function (item, k) {
            var last = k === node._items.length - 1;
            if (!last) code.push(SPLIT, 0);
            var from = code.length;
            emit(item, behind);
            if (!last) {
              code.push(JUMP, 0);
              exits.push(code.length - 1);
              code[from - 1] = code.length;
            }
          });
          exits.forEach(function (k) { code[k] = code.length; });
          break;
        case "group":
          code.push(SAVE, 2 * node._index + (behind ? 1 : 0));
          emit(node._body, behind);
          code.push(SAVE, 2 * node._index + (behind ? 0 : 1));
          break;
        case "start":
        case "end":
          code.push(node._type === "start" ? START : END, node._multiline);
          break;
        case "word":
          code.push(WORD, node._negative, node._test);
          break;
        case "back":
          code.push(BACK, behind, node._groups, node._fold);
          break;
        case "look":
          a = registers++;
          if (node._negative) {
            code.push(NOT, a, 0);
            b = code.length;
            emit(node._body, node._behind);
            code.push(NOT_END, a);
            code[b - 1] = code.length;
          } else {
            b = registers++;
            code.push(LOOK, a, b);
            emit(node._body, node._behind);
            code.push(LOOK_END, a, b);
          }
          break;
        default:
          if (node._max === 0) break;
          if (node._body._type === "char" && !node._lazy) {
            code.push(STAR, node._body._test, node._min, node._max, behind);
            break;
          }
          a = registers++;
          b = registers++;
          code.push(SET, a);
          c = code.length;
          code.push(LOOP, a, node._min, node._max, node._lazy, 0, SAVE, b);
          if (node._to > node._from) code.push(CLEAR, node._from, node._to);
          emit(node._body, behind);
          code.push(NEXT, a, b, node._min, c);
          code[c + 5] = code.length;
      }
    }

    // What the first character of every match passes, or undefined when it is
    // not known: spares a lookbehind at the positions that fail anyway.
    function first(node) {
      switch (node._type) {
        case "char": return node._test;
        case "group": return first(node._body);
        case "repeat": return node._min > 0 ? first(node._body) : void 0;
        case "sequence":
          for (var i = 0; i < node._items.length; i++) if (["start", "end", "word", "look"].indexOf(node._items[i]._type) < 0) return first(node._items[i]);
      }
    }

    // Whether every match starts at the start of the text.
    function anchored(node) {
      switch (node._type) {
        case "start": return !node._multiline;
        case "sequence": return node._items.length > 0 && anchored(node._items[0]);
        case "choice": return node._items.every(anchored);
        case "look": return !node._negative && !node._behind && anchored(node._body);
        case "group": return anchored(node._body);
        case "repeat": return node._min > 0 && anchored(node._body);
      }
      return false;
    }

    scan();
    var root = disjunction([]);
    if (at < source.length) fail();
    references.forEach(function (node) {
      node._groups = names.filter(function (n) { return n[0] === node._name; }).map(function (n) { return n[1]; });
      if (!node._groups.length) fail();
    });
    registers = 2 * groups + 2;
    emit(root, false);
    code.push(MATCH);
    return { _code: code, _registers: registers, _groups: groups, _names: names, _anchored: anchored(root), _first: first(root) };
  }

  function accepts(test, c) { return typeof test === "number" ? test === c : test(c); }

  // Matches `program` in `text` at `start`: the registers, or null.
  function run(program, text, start, unicode) {
    var code = program._code, pc = 0, at = start, length = text.length, registers = new Array(program._registers).fill(-1);
    // What to undo and where to go on, in threes: (address, position, the
    // position up to which one character less is another choice, or -1),
    // or (~register, old value, 0).
    var stack = [];
    function write(r, value) {
      stack.push(~r, registers[r], 0);
      registers[r] = value;
    }
    // The start of the character that ends at `i`.
    function previous(i) {
      return unicode && i > 1 && isLow(text.charCodeAt(i - 1)) && isHigh(text.charCodeAt(i - 2)) ? i - 2 : i - 1;
    }
    function read(i) { return unicode ? text.codePointAt(i) : text.charCodeAt(i); }
    function next(i) { return i + (read(i) > 0xffff ? 2 : 1); }
    // Under `u`, an assertion may hold in the middle of a pair, as in the
    // Dart VM and V8, but no character is read from there.
    function inside(i) { return unicode && i > 0 && i < length && previous(i + 1) < i; }
    // Undoes down to `height`, or to the last choice (true).
    function back(height) {
      while (stack.length > 0 && stack.length !== height) {
        var low = stack.pop(), value = stack.pop(), address = stack.pop();
        if (address < 0) registers[~address] = value;
        else if (height < 0) {
          pc = address;
          at = value;
          if (value !== low && low >= 0) stack.push(address, value > low ? previous(value) : next(value), low);
          return true;
        }
      }
      return false;
    }
    function reference(behind, groups, fold) {
      if (inside(at)) return false;
      for (var k = 0; k < groups.length; k++) {
        var from = registers[2 * groups[k]], to = registers[2 * groups[k] + 1];
        if (from < 0 || to < 0) continue;
        var begin = behind ? at - to + from : at, i = begin, end = begin + to - from;
        if (begin < 0 || end > length || inside(begin)) return false;
        while (from < to) {
          var x = read(from), y = read(i);
          if (x !== y && !(fold && fold(x)(y))) return false;
          from += x > 0xffff ? 2 : 1;
          i += y > 0xffff ? 2 : 1;
        }
        if (i !== end) return false;
        at = behind ? begin : end;
        return true;
      }
      return true;
    }
    for (;;) {
      var ok = true, a = code[pc + 1], b = code[pc + 2], c, n;
      switch (code[pc]) {
        case FORWARD:
          if (ok = at < length && !inside(at) && accepts(a, c = read(at))) at += c > 0xffff ? 2 : 1;
          pc += 2;
          break;
        case BACKWARD:
          if (ok = at > 0 && !inside(at) && accepts(a, read(c = previous(at)))) at = c;
          pc += 2;
          break;
        case SPLIT:
          stack.push(a, at, -1);
          pc += 2;
          break;
        case JUMP:
          pc = a;
          break;
        case SAVE:
          write(a, at);
          pc += 2;
          break;
        case CLEAR:
          for (; a < b; a++) if (registers[a] >= 0) write(a, -1);
          pc += 3;
          break;
        case SET:
          write(a, 0);
          pc += 2;
          break;
        case LOOP: // counter, min, max, lazy, exit
          n = registers[a];
          c = code[pc + 5];
          pc += 6;
          if (n >= b) {
            if (n >= code[pc - 3]) pc = c;
            else if (code[pc - 2]) {
              stack.push(pc, at, -1);
              pc = c;
            } else stack.push(c, at, -1);
          }
          break;
        case NEXT: // counter, start of the iteration, min, loop
          n = registers[a];
          c = code[pc + 3];
          // An empty iteration counts only towards the minimum, and a huge
          // minimum is not worth counting.
          ok = at !== registers[b] || n < c;
          write(a, at === registers[b] && c - n > 1000 ? c - 1000 : n + 1);
          pc = code[pc + 4];
          break;
        case START:
          ok = at === 0 || a && isBreak(text.charCodeAt(at - 1));
          pc += 2;
          break;
        case END:
          ok = at === length || a && isBreak(text.charCodeAt(at));
          pc += 2;
          break;
        case WORD: // negative, test
          ok = ((at > 0 && b(text.charCodeAt(at - 1))) !== (at < length && b(text.charCodeAt(at)))) !== a;
          pc += 3;
          break;
        case BACK:
          ok = reference(a, b, code[pc + 3]);
          pc += 4;
          break;
        case LOOK: // height, position
          write(b, at);
          write(a, 0);
          registers[a] = stack.length;
          pc += 3;
          break;
        case LOOK_END:
          // The choices inside are gone; what they wrote is still undone.
          for (c = n = registers[a]; c < stack.length; c += 3) if (stack[c] < 0) {
            stack[n++] = stack[c];
            stack[n++] = stack[c + 1];
            stack[n++] = 0;
          }
          stack.length = n;
          at = registers[b];
          pc += 3;
          break;
        case NOT: // height, address after it
          write(a, 0);
          registers[a] = stack.length;
          stack.push(b, at, -1);
          pc += 3;
          break;
        case NOT_END:
          back(registers[a]);
          ok = false;
          break;
        case STAR: // test, min, max, behind: greedy, one character
          c = b ? -1 : at;
          ok = code[pc + 4];
          for (n = 0; n < code[pc + 3] && (ok ? at > 0 : at < length) && !inside(at) && accepts(a, read(ok ? previous(at) : at));) {
            at = ok ? previous(at) : next(at);
            if (++n === b) c = at;
          }
          pc += 5;
          if (at !== c && c >= 0) stack.push(pc, ok ? next(at) : previous(at), c);
          ok = c >= 0;
          break;
        default:
          registers[0] = start;
          registers[1] = at;
          return registers;
      }
      if (!ok && !back(-1)) return null;
    }
  }

  function own(object, name, value) { Object.defineProperty(object, name, { value: value, writable: true, enumerable: true, configurable: true }); }

  function Engine(pattern, flags) {
    this.flags = "gimsuy".split("").filter(function (f) { return flags.indexOf(f) >= 0; }).join("");
    if (this.flags.length !== flags.length) throw new SyntaxError(flags);
    var has = function (f) { return flags.indexOf(f) >= 0; };
    this.global = has("g");
    this.ignoreCase = has("i");
    this.multiline = has("m");
    this.dotAll = has("s");
    this.unicode = has("u");
    this.sticky = has("y");
    this.lastIndex = 0;
    this._text = pattern;
    this._program = compile(pattern, this.unicode, this.ignoreCase, this.multiline, this.dotAll);
  }
  Engine.prototype = Object.create(RegExp.prototype);
  // What `RegExp.prototype` answers only for its own objects.
  ["flags", "global", "ignoreCase", "multiline", "dotAll", "unicode", "sticky"].forEach(function (n) { own(Engine.prototype, n, false); });
  Object.defineProperty(Engine.prototype, "source", {
    configurable: true,
    get: function () {
      var names = { "\n": "\\n", "\r": "\\r", "\u2028": "\\u2028", "\u2029": "\\u2029", "/": "\\/" };
      return this._text.replace(/\\?[\n\r\u2028\u2029]|\\[^]|\[(?:\\[^]|[^\]\\\n\r\u2028\u2029])*\]|\//g, function (x) { return names[x.length === 2 && names[x[1]] ? x[1] : x] || x; }) || "(?:)";
    }
  });
  own(Engine.prototype, "test", function (text) { return this.exec(text) !== null; });
  // The registers of the first match from `at`, or null.
  function search(regexp, text, at, sticky) {
    var program = regexp._program, first = program._first, found = null;
    for (; at <= text.length; at++) {
      // The second half of a pair is left to `run`.
      if ((first === void 0 || at < text.length && accepts(first, regexp.unicode ? text.codePointAt(at) : text.charCodeAt(at))) && (found = run(program, text, at, regexp.unicode)) || sticky || program._anchored) break;
    }
    return found;
  }
  // Group `i` of a match.
  function part(text, found, i) {
    return found[2 * i] < 0 || found[2 * i + 1] < 0 ? void 0 : text.slice(found[2 * i], found[2 * i + 1]);
  }
  own(Engine.prototype, Symbol.split, function (text, limit) {
    text = String(text);
    limit = limit === void 0 ? 4294967295 : limit >>> 0;
    var result = [], from = 0, at = 0, found;
    if (!limit) return result;
    if (!text) return search(this, text, 0) ? result : [text];
    while (at < text.length && (found = search(this, text, at)) && found[0] < text.length) {
      if (found[1] === from) {
        at += this.unicode && text.codePointAt(at) > 0xffff ? 2 : 1;
        continue;
      }
      result.push(text.slice(from, found[0]));
      if (result.length === limit) return result;
      from = at = found[1];
      for (var i = 1; i <= this._program._groups; i++) {
        result.push(part(text, found, i));
        if (result.length === limit) return result;
      }
    }
    result.push(text.slice(from));
    return result;
  });
  own(Engine.prototype, "exec", function (text) {
    text = String(text);
    var program = this._program, moves = this.global || this.sticky;
    var at = moves ? Math.min(Math.max(Math.trunc(this.lastIndex) || 0, 0), 9007199254740991) : 0;
    // From the middle of a pair, the pair is what comes next.
    if (this.unicode && at > 0 && at < text.length && isLow(text.charCodeAt(at)) && isHigh(text.charCodeAt(at - 1))) at--;
    var found = search(this, text, at, this.sticky);
    if (moves) this.lastIndex = found ? found[1] : 0;
    if (!found) return null;
    var result = [], groups;
    for (var i = 0; i <= program._groups; i++) result.push(part(text, found, i));
    if (program._names.length) {
      groups = Object.create(null);
      program._names.forEach(function (n) { if (!(n[0] in groups) || result[n[1]] !== void 0) groups[n[0]] = result[n[1]]; });
    }
    result.index = found[0];
    result.input = text;
    result.groups = groups;
    return result;
  });
  return function (source, flags) { return new Engine(source, flags); };
})();
