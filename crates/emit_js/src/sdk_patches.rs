//! Small source patches of the DDC SDK for the production profile, which
//! compiles the SDK through our own pipeline (`docs/JS-PRODUCAO-TAMANHO.md`
//! §12).
//!
//! DDC compiles a few runtime functions with a `dynamic` receiver, so they go
//! through `dart.dload`/`dart.dsend`. Those helpers pull in the whole
//! `noSuchMethod` path (`InvocationImpl`, `Map.fromIterable`, the map
//! classes): in a closed world every program pays for it, `print('hi')`
//! included. Most patches state the static type the code already has by
//! contract, without changing what it computes. The others, which say so,
//! give the runtime of the development compiler the behavior of dart2js:
//!
//! * `diagnoseIndexError(indexable, index)` reads `indexable.length`. Every
//!   caller passes a JavaScript indexable (`JSArray`, `JSString`, a typed
//!   array, a DOM list), whose JavaScript `length` is the Dart one;
//! * `stringContainsUnchecked(receiver, other, startIndex)` receives the
//!   `Pattern` of `String.contains`;
//! * `JSNoSuchMethodError` (the extension of the JavaScript `TypeError`,
//!   live in every program) builds its message with four `RegExp`s and
//!   `String.split`, which kept `JSSyntaxRegExp`, `FormatException` and the
//!   match iterators. The same JavaScript regular expressions now run
//!   directly (`new RegExp(source).exec(message)`, which is what
//!   `firstMatch` does) and the stack is cut with the JavaScript `split`.
//!
//! The patched file replaces the original through the overlay of
//! [`SdkLayout`] (the content changes, the path stays), so the SDK cache key
//! covers it. Every patch finds its text in the SDKs 3.6.2 and 3.14.5, which the
//! tests check. In another one, a patch without its text is left out, and the
//! compilation says which ([`apply`]): the output is larger, or has the defect
//! that the patch corrects.

use dartforge_elements::sdk::{SdkLayout, SdkVersion};
use dartforge_elements::sdk_symbols::write_by_content;
use dartforge_frontend::LanguageVersion;
use std::path::{Path, PathBuf};

mod tokens;
mod v3_14;

/// The JavaScript function that finds the native class of an object by its
/// tag, as dart2js does (`getNativeInterceptor`). The runtime installs each
/// `@Native` class on the constructor that is a global of this page, which
/// misses a host interface without one (`DOMFileSystem`) and every object of
/// another frame. It runs only after the usual lookup finds nothing.
///
/// The class goes onto the prototype that has the tag, so the usual lookup
/// answers from then on; a prototype without a class is remembered. An object
/// of a subinterface may arrive after one of its superinterface: the marker is
/// a getter, which looks for the more specific class first. The same marker
/// goes onto a global interface when the runtime misses the constructor of a
/// subclass (`registered`): a `FileWriter` inherits from `EventTarget`, the base
/// of whatever a host adds as well. The other interfaces keep a plain marker.
/// The peers of the language's own types do not count, as in dart2js, whose
/// table has only the `@Native` classes: a `new Number(1)` has the members of a
/// Dart number in its prototype and no class in `more`. `more` are other keys
/// that the runtime reads the class of an object with.
///
/// With `lists`, also the arrays and the typed data of another realm. What kind
/// of list an object is, the engine says (`view` reads the kind inside the
/// object: a tag of the page does not change it), and the members go onto the
/// prototype that the realm has for this kind, never onto one that another kind
/// may share. Where that prototype is frozen or is not in the chain, they go onto
/// one put over it (`made`), once, with the members that the kind has in JavaScript:
/// the chain may have none of them.
macro_rules! native_class_by_tag {
    () => {
        r##"((classes, key, install, lists, ...more) => {
  const unknown = new WeakSet(), made = new WeakSet(), frozen = new WeakMap(), bare = {}, tagKey = Symbol.toStringTag, peers = new Map(), shared = new Set(), guards = new WeakSet();
  // The prototypes with a class of above that `registered` may still add members to. An
  // engine without `WeakRef` keeps those of a window that is gone.
  const weak = (proto) => globalThis.WeakRef ? new WeakRef(proto) : {deref: () => proto};
  let marked = [], limit = 64;
  const own = (object, name) => Object.prototype.hasOwnProperty.call(object, name);
  const define = (object, name, value) => Object.defineProperty(object, name, {value, writable: true, configurable: true});
  // The prototypes from `first` up. A proxy may answer with one that it gave before, or
  // with a new one each time, and the engine too gives up at some length.
  const chain = function*(first) {
    const seen = new Set();
    for (let proto = first; proto !== null && !seen.has(proto) && seen.size < 1e5; proto = Object.getPrototypeOf(proto)) {
      seen.add(proto);
      yield proto;
    }
  };
  const views = Object.getPrototypeOf(Uint8Array.prototype), view = Object.getOwnPropertyDescriptor(views, tagKey).get;
  // The constructor of a prototype, without running a getter of the page.
  const maker = (proto) => (Object.getOwnPropertyDescriptor(proto, "constructor") || bare).value;
  const listed = (object, name, first, known, passes) => {
    const array = name === "Array", type = classes.get(name);
    if (!type) return known;
    if (made.has(first) && first[key] === type) return type;
    let proto = null;
    for (const each of chain(first)) {
      if (array ? Array.isArray(each) : name === "DataView" ? own(each, "getInt8") : own(each, "BYTES_PER_ELEMENT") && ((passes ? maker(each) : each.constructor) || bare).name === name) {
        proto = each;
        break;
      }
    }
    if (passes && (proto === null || !own(proto, key) && !Object.isExtensible(proto))) return known;
    // The prototype of the arrays of a realm is an array too.
    if (proto === null && array && own(object, "constructor") && object.constructor.prototype === object) proto = object;
    if (proto === null || !own(proto, key) && !Object.isExtensible(proto)) {
      const below = first || bare;
      let over = frozen.get(below);
      if (!over) frozen.set(below, over = new Map());
      proto = over.get(name);
      if (!proto) {
        over.set(name, proto = Object.create(first, Object.getOwnPropertyDescriptors(array ? Array.prototype : views)));
        made.add(proto);
        // `subarray` and `slice` of typed data make what the constructor says.
        if (!array) for (const each of ["constructor", "BYTES_PER_ELEMENT"]) define(proto, each, globalThis[name].prototype[each]);
      }
      if (!Reflect.setPrototypeOf(object, proto)) return known;
    }
    if (!own(proto, key)) mark(proto, type, true);
    return type;
  };
  const find = (object, limit, known) => {
    if (typeof object != "object" || object === null) return known;
    let first = null, list;
    try {
      list = lists && (Array.isArray(object) ? "Array" : view.call(object));
      first = Object.getPrototypeOf(object);
      if (list) return listed(object, list, first, known);
      if (first === null || first === Object.prototype || unknown.has(first) || own(object, key)) return known;
      if (own(first, key) && more.every((name) => own(first, name))) {
        // In development the class is the one that the object itself reads, as in DDC: a
        // proxy may answer with this prototype and not have its members. One that throws
        // says nothing of the prototype.
        list = !lists;
        return lists || object[key] === first[key] ? first[key] : known;
      }
      let tag = own(object, tagKey) ? null : object[tagKey];
      for (const proto of chain(first)) {
        if (proto === limit) break;
        if (proto !== first) tag = own(proto, tagKey) ? proto[tagKey] : null;
        const found = typeof tag == "string" && Object.isExtensible(proto) && !/^(Array|BigInt|Boolean|Error|Function|Number|RangeError|String|Symbol|TypeError)$/.test(tag) && classes.get(tag);
        if (found) {
          mark(proto, found);
          return found;
        }
      }
    } catch (_) {}
    if (first !== null && !list) unknown.add(first);
    return known;
  };
  // The names of the members that the classes from `type` up to `base` declare.
  const declared = (type, base, names) => {
    for (; typeof type == "function" && type !== base; type = Object.getPrototypeOf(type)) {
      for (const name of Object.getOwnPropertySymbols(type.prototype)) names.add(name);
    }
    return names;
  };
  // A use asks for the member before the class. So the members of `proto` with these
  // names first look for the class of the object: it may be one below, with its own.
  const guard = (proto, names) => {
    for (const name of Object.getOwnPropertySymbols(proto)) {
      const had = names.has(name) && Object.getOwnPropertyDescriptor(proto, name);
      if (!had || !had.configurable || guards.has(had.get)) continue;
      const at = (object) => {
        if (object !== proto && Object.getPrototypeOf(object) !== proto) {
          find(object, proto);
          for (const below of chain(Object.getPrototypeOf(object))) {
            if (below === proto) break;
            const member = Object.getOwnPropertyDescriptor(below, name);
            if (member) return member;
          }
        }
        return had;
      };
      const get = function() {
        const member = at(this);
        return member.get ? member.get.call(this) : member.value;
      };
      guards.add(get);
      Object.defineProperty(proto, name, {
        get,
        set(value) {
          const member = at(this);
          if (member.set) member.set.call(this, value);
          else if (member.writable) define(this, name, value);
        },
        configurable: true
      });
    }
  };
  const mark = (proto, found, list) => {
    let peer = list ? maker(proto) : proto.constructor;
    if (typeof peer != "function" || peer.prototype !== proto) {
      peer = function() {};
      peer.prototype = proto;
      if (!list) define(proto, "constructor", peer);
    }
    install(peer, found);
    look(proto, found);
    if (!list) {
      const names = new Set();
      for (const type of classes.values()) if (found.isPrototypeOf(type)) declared(type, found, names);
      if (names.size) guard(proto, names);
      if (marked.push([weak(proto), found]) > limit) {
        marked = marked.filter(([above]) => above.deref());
        limit = 2 * marked.length + 64;
      }
    }
  };
  const look = (proto, found) => {
    for (const marker of [key, ...more]) Object.defineProperty(proto, marker, {
      get() {
        return this === proto || Object.getPrototypeOf(this) === proto ? found : find(this, proto, found);
      },
      set(value) {
        define(this, marker, value);
      },
      configurable: true
    });
  };
  const share = (type) => {
    // A class without a registered peer is kept too: its peer may still come.
    for (; typeof type == "function" && !shared.has(type); type = Object.getPrototypeOf(type)) {
      const protos = peers.get(type);
      shared.add(type);
      if (protos) {
        for (const proto of protos) look(proto, type);
        return;
      }
    }
  };
  const lookup = (object) => find(object);
  // The class of a typed list, by what the engine says that it is.
  lookup.list = (object) => classes.get(view.call(object));
  // For a list that comes into the program, which may only pass through it: the members
  // go onto the prototype of its realm, and the object itself stays as it is. No getter
  // of the page runs.
  lookup.enters = (object) => {
    listed(object, Array.isArray(object) ? "Array" : view.call(object) || "DataView", Object.getPrototypeOf(object), null, true);
  };
  lookup.registered = (peer, type) => {
    const proto = peer == null ? null : peer.prototype;
    for (const [above, base] of marked) {
      const at = base.isPrototypeOf(type) && above.deref();
      if (at) guard(at, declared(type, base, new Set()));
    }
    if (proto == null) {
      share(Object.getPrototypeOf(type));
      share(classes.get("EventTarget"));
      for (let base = Object.getPrototypeOf(type); typeof base == "function"; base = Object.getPrototypeOf(base)) {
        for (const above of peers.get(base) || []) guard(above, declared(type, base, new Set()));
      }
    } else if (own(proto, key)) {
      if (shared.has(type)) look(proto, type);
      else if (peers.has(type)) peers.get(type).push(proto);
      else peers.set(type, [proto]);
    }
  };
  return lookup;
})"##
    };
}
pub(crate) use native_class_by_tag;

/// The implementation of `dart:developer`.
const DEVELOPER: &str = "_internal/js_dev_runtime/patch/developer_patch.dart";

/// (switch, file under the SDK's `lib/`, original text, replacement). The
/// switch is an environment variable that, set to `0`, leaves the patch out
/// (`DARTFORGE_JSPROD_SDK_PATCHES=0` leaves them all out).
type Patch = (
    Option<&'static str>,
    &'static str,
    &'static str,
    &'static str,
);

/// The patches of the SDK, in the text of 3.6.2: one that 3.14 only breaks into
/// other lines is found there too ([`tokens`]). [`ONLY_3_6`] and [`ONLY_3_14`] say
/// which are of one version.
const PATCHES: &[Patch] = &[
    // `Uri.base` where there is no `location`, such as in Node: `null`, as in
    // dart2js, which makes `Uri.base` throw an `UnsupportedError`; not `''`,
    // which it took for a URI.
    (
        None,
        "_internal/js_dev_runtime/private/js_helper.dart",
        r#"  static String currentUri() {
    // In a browser return self.location.href.
    if (JS<bool>('!', '!!#.location', dart.global_)) {
      return JS<String>('!', '#.location.href', dart.global_);
    }

    // TODO(vsm): Consider supporting properly in non-browser settings.
    return '';
  }"#,
        r#"  static String? currentUri() =>
      JS<String?>('', '#.location?.href ?? null', dart.global_);"#,
    ),
    (
        None,
        "_internal/js_dev_runtime/patch/core_patch.dart",
        "    String uri = Primitives.currentUri();",
        "    String? uri = Primitives.currentUri();",
    ),
    // `int` and `double` have one prototype here, with the members of both. In
    // dart2js those of `JSInt` alone (`js_runtime/lib/js_number.dart`) do not
    // exist on a number that is not an integer; an infinity is one. The last two
    // are of Dart 3.13. `null` is the answer for a member that is not there.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "_canonicalMember(obj, name) {\n",
        r##"bool _isOnlyOfInt(n) => JS<bool>(
    '!',
    r'''# === "isEven" || # === "isOdd" || # === "bitLength" || # === "~" ||
        # === "toSigned" || # === "toUnsigned" || # === "gcd" || # === "modPow" ||
        # === "modInverse" || # === "oneBitCount" || # === "trailingZeroBitCount"''',
    n, n, n, n, n, n, n, n, n, n, n);

_canonicalMember(obj, name) {
  if (JS<bool>('!', 'typeof # == "number" && Math.floor(#) !== #', obj, obj, obj) &&
      _isOnlyOfInt(name)) {
    return null;
  }
"##,
    ),
    // That call fails with all its arguments.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "    return noSuchMethod(obj, InvocationImpl(displayName, args, isMethod: true));\n",
        r##"    return noSuchMethod(
        obj,
        InvocationImpl(displayName, args,
            namedArguments: named,
            typeArguments: JS('!', '# || []', typeArgs),
            isMethod: true));
"##,
    ),
    // The native class of an object whose constructor the runtime did not find
    // among the globals (`native_class_by_tag`). `WEB_PEERS` is `true` in a
    // program with a web library or with JavaScript interop, the only ones with
    // such objects; the others keep the code of the SDK.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        "final _extensionMap = JS('', 'new Map()');\n",
        concat!(
            "final _extensionMap = JS('', 'new Map()');\n\n",
            "/// The native class of an object by its JavaScript tag, or null.\n",
            "final _nativeClassByTag = JS('', r'''",
            native_class_by_tag!(),
            "(#, #, #, true, #)''', _extensionMap, _extensionType, _applyExtension, _objectType);\n"
        ),
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        r##"applyExtension(name, nativeObject) {
"##,
        "applyExtension(name, nativeObject) {\n  if (JS_GET_FLAG('WEB_PEERS') &&\n      (JS<bool>('!', '#(#) != null', _nativeClassByTag, nativeObject) ||\n          JS<bool>('!', '#[#] != null', nativeObject, _extensionType))) {\n    return;\n  }\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        r##"  JS('', '#.set(#, #)', _extensionMap, name, dartExtType);
  var jsType = JS('', '#[#]', global_, name);
  _applyExtension(jsType, dartExtType);
"##,
        r##"  JS('', '#.set(#, #)', _extensionMap, name, dartExtType);
  var jsType = JS('', '#[#]', global_, name);
  _applyExtension(jsType, dartExtType);
  if (JS_GET_FLAG('WEB_PEERS')) {
    JS('', '#.registered(#, #)', _nativeClassByTag, jsType, dartExtType);
  }
"##,
    ),
    // The file system of an entry and its root, whose interfaces have no global
    // constructor: nothing else looks for their classes before the first member.
    (
        None,
        "html/dart2js/html_dart2js.dart",
        "  FileSystem? get filesystem native;\n",
        r##"  FileSystem? get filesystem {
    final value = _filesystem;
    if (value != null) applyExtension('DOMFileSystem', value);
    return value;
  }

  @JSName('filesystem')
  FileSystem? get _filesystem native;
"##,
    ),
    (
        None,
        "html/dart2js/html_dart2js.dart",
        "  DirectoryEntry? get root native;\n",
        r##"  DirectoryEntry? get root {
    final value = _root;
    if (value != null) applyExtension('DirectoryEntry', value);
    return value;
  }

  @JSName('root')
  DirectoryEntry? get _root native;
"##,
    ),
    // A browser whose `FontFaceSet` is not global gives its prototype no
    // constructor of its own either: the inherited one is `EventTarget`, and
    // every object below it became a `FontFaceSet`.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/runtime.dart",
        r##"        $window.FontFaceSet = Object.getPrototypeOf($window.document.fonts).constructor;
"##,
        r##"        let fonts = Object.getPrototypeOf($window.document.fonts), type = fonts.constructor;
        if (type.prototype !== fonts) {
          (type = function() {}).prototype = fonts;
          Object.defineProperty(fonts, "constructor", {value: type, writable: true, configurable: true});
        }
        $window.FontFaceSet = type;
"##,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/rtti.dart",
        r##"        if (classRef == null) classRef = JS_CLASS_REF(LegacyJavaScriptObject);
"##,
        r##"        if (JS_GET_FLAG('WEB_PEERS') && classRef == null) {
          classRef = JS('', '#(#)', _nativeClassByTag, obj);
        }
        if (classRef == null) classRef = JS_CLASS_REF(LegacyJavaScriptObject);
"##,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/rtti.dart",
        r##"      // Otherwise assume this is a JS interop object.
      return TYPE_REF<LegacyJavaScriptObject>();
"##,
        r##"      if (JS_GET_FLAG('WEB_PEERS') &&
          JS<bool>('!', '#(#) != null', _nativeClassByTag, obj)) {
        return rti.instanceType(obj);
      }
      // Otherwise assume this is a JS interop object.
      return TYPE_REF<LegacyJavaScriptObject>();
"##,
    ),
    // A JavaScript object that no Dart class describes has, as in dart2js
    // (`LegacyJavaScriptObject`), the members of `Object` and the `external`
    // instance members of the program's `package:js` classes, under their Dart
    // names, and nothing else: a dynamic read, write or call of another member
    // ends in `noSuchMethod`, where the runtime of the development compiler
    // used the property of the object (JS158). A read of a getter, a field or
    // a method (its tear-off); a write of a setter or a field that is not
    // final; a call of a method with a number of positional arguments that it
    // takes, or through a getter or a field, without named arguments. The
    // type arguments of such a call are left out, as dart2js does. The
    // bootstrap lists the members (`Ctx::foreign_member_table`). The
    // development profile keeps the DDC's answer.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "dloadRepl(obj, field) => dload(obj, replNameLookup(obj, field));\n",
        r##"/// Whether a dynamic access to [name] of a JavaScript object that no Dart
/// class describes uses its property: a read ([kind] 1), a write (2) or a call
/// with [count] positional arguments (4) of a member of `Object` (which has
/// no setter, and takes no argument or, `noSuchMethod` and `==`, one) or of a
/// member of a `package:js` class (`dart.foreignMembers`, from the bootstrap).
bool _foreignMember(Object? name, int kind, int count) => JS<bool>(
    '!',
    r'''((n, k, c) => {
      if (n === "toString" && (k === 1 || k === 4 && c === 0)) return true;
      if ((n === "noSuchMethod" || n === "_equals") &&
          (k === 1 || k === 4 && c === 1)) return true;
      if ((n === "hashCode" || n === "runtimeType") && k === 1) return true;
      const t = dart.foreignMembers;
      if (t === void 0 || typeof n != "string" ||
          !Object.prototype.hasOwnProperty.call(t, n)) return false;
      const e = t[n];
      if ((e[0] & k) !== 0) return true;
      if (k !== 4) return false;
      for (let i = 1; i < e.length; i += 2) if (c >= e[i] && c <= e[i + 1]) return true;
      return false;
    })(#, #, #)''',
    name,
    kind,
    count);

dloadRepl(obj, field) => dload(obj, replNameLookup(obj, field));
"##,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"    if (isJsInterop(obj)) return JS('', '#[#]', obj, f);
"##,
        r##"    if (JS_GET_FLAG('WEB_PEERS') &&
        isJsInterop(obj) &&
        JS<bool>('!', '#(#) != null', _nativeClassByTag, obj) &&
        !isJsInterop(obj)) {
      return dload(obj, field);
    }
    if (isJsInterop(obj) && _foreignMember(f, 1, 0)) return JS('', '#[#]', obj, f);
"##,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"    if (isJsInterop(obj)) return JS('', '#[#] = #', obj, f, value);
"##,
        r##"    if (JS_GET_FLAG('WEB_PEERS') &&
        isJsInterop(obj) &&
        JS<bool>('!', '#(#) != null', _nativeClassByTag, obj) &&
        !isJsInterop(obj)) {
      return dput(obj, field, value);
    }
    if (isJsInterop(obj) && _foreignMember(f, 2, 0)) {
      return JS('', '#[#] = #', obj, f, value);
    }
"##,
    ),
    // The tear-off `call` of a JavaScript function, through `dynamic` or the
    // type `Function`, is no member of it either (JS158): `noSuchMethod`, as
    // in dart2js, unless a `package:js` class declares `call`. A Dart
    // function is still its own `call`.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"  if (JS('!', 'typeof # == "function" && # == "call"', obj, field)) {
    return obj;
  }
"##,
        r##"  if (JS<bool>('!', 'typeof # == "function" && # == "call"', obj, field) &&
      (!isJsInterop(obj) || _foreignMember(field, 1, 0))) {
    return obj;
  }
"##,
    ),
    // `RegExp.allMatches` steps over the pair at the end of an empty match, as
    // on the VM. It looked at the position where the search began: from the
    // middle of a pair, where the match is before that position, it never
    // ended (JS209; the development profile has the same correction,
    // `patch_dart_sdk`).
    (
        None,
        "_internal/js_dev_runtime/private/regexp_helper.dart",
        r#"              _nextIndex + 1 < string.length &&
              _isLeadSurrogate(string.codeUnitAt(_nextIndex)) &&
              _isTrailSurrogate(string.codeUnitAt(_nextIndex + 1))) {"#,
        r#"              nextIndex + 1 < string.length &&
              _isLeadSurrogate(string.codeUnitAt(nextIndex)) &&
              _isTrailSurrogate(string.codeUnitAt(nextIndex + 1))) {"#,
    ),
    // The same search gives `String.indexOf` a position before its start.
    (
        None,
        "_internal/js_dev_runtime/private/js_string.dart",
        "      return (match == null) ? -1 : match.start;\n    }\n    var length = this.length;",
        "      return (match == null)\n          ? -1\n          : match.start < start\n              ? start\n              : match.start;\n    }\n    var length = this.length;",
    ),
    // A dynamic call of a name that only JavaScript gives to every object or
    // function (`valueOf`, `hasOwnProperty`, `bind`) finds no member of the Dart
    // object, as in dart2js; the same for a dynamic read from a record, whose
    // fields are getters of the class of its shape. It is asked only after the
    // function has no signature, where no call of a Dart function gets, and a
    // field that holds that very function of JavaScript is still a field.
    // Nothing of those two prototypes is read, which could run a getter.
    // The development profile has the same correction (`patch_dart_sdk`).
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "  if (ftype == null) {\n    // TODO(leafp): Allow JS objects to go through?\n",
        r##"  if (ftype == null) {
    if (JS<bool>('!', '''# !== void 0 && (# in Object.prototype ||
            typeof # == "function" && # in Function.prototype)''',
            obj, displayName, obj, displayName) &&
        !isJsInterop(obj) &&
        JS<bool>('!', '''((o) => {
          while (o !== null && !Object.prototype.hasOwnProperty.call(o, #)) o = Object.getPrototypeOf(o);
          if (o !== Object.prototype && o !== Function.prototype) return false;
          const member = Object.getOwnPropertyDescriptor(o, #);
          return member.get !== void 0 || member.value === #;
        })(#)''', displayName, displayName, f, obj)) {
      return callNSM('Dynamic call of null.');
    }
"##,
    ),
    // A dynamic call of a field or a getter is a call of its value, which refuses
    // it by itself: a function, or `null`, has no `noSuchMethod` but that of
    // `Object`. DDC gives it to the `noSuchMethod` of the object that has the member
    // (UP194). The value is the one that is called, and not the `call` of an object,
    // and a method has its type in the class, so nothing more is asked when the call
    // is accepted (JS386; the development profile has the same, `patch_dart_sdk`).
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"  var originalTarget = JS<bool>('!', '# === void 0', obj) ? f : obj;
"##,
        r##"  var originalTarget = JS<bool>('!', '# === void 0', obj) ? f : obj;
  final value = f;
"##,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"    ftype = JS<rti.Rti?>('', '#[#]', f, JS_GET_NAME(JsGetName.SIGNATURE_NAME));
  }
"##,
        r##"    ftype = JS<rti.Rti?>('', '#[#]', f, JS_GET_NAME(JsGetName.SIGNATURE_NAME));
    if (ftype != null &&
        JS<bool>('!', '# === # && # !== void 0', f, value, obj)) {
      originalTarget = f;
      displayName = 'call';
    }
  }
"##,
    ),
    // The same for a field that holds `null`, which is not a member that does not
    // exist, nor one with a setter alone. A function has no field: `caller` and
    // `arguments` are of JavaScript.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"  // No such method if dart object and ftype is missing.
"##,
        r##"  if (f == null &&
      ftype == null &&
      obj != null &&
      JS<bool>('!', '''((o) => {
        while (o !== null && !Object.prototype.hasOwnProperty.call(o, #)) o = Object.getPrototypeOf(o);
        const member = o === null ? null : Object.getOwnPropertyDescriptor(o, #);
        return member !== null && (member.get !== void 0 || "value" in member);
      })(typeof # == "function" ? null : Object(#))''', symbol, symbol, obj, obj)) {
    return _checkAndCall(
        null, null, JS('', 'void 0'), typeArgs, args, named, 'call');
  }
  // No such method if dart object and ftype is missing.
"##,
    ),
    // The named arguments of a refused dynamic call, the only ones that get here, come
    // in the order of their names, as on the VM and in dart2js.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"    if (namedArgs == null) return const {};
"##,
        r##"    if (namedArgs == null) return const {};
    namedArgs = JS('', '''((named) => {
      const sorted = Object.create(null);
      for (const name of Object.getOwnPropertyNames(named).sort()) sorted[name] = named[name];
      return sorted;
    })(#)''', namedArgs);
"##,
    ),
    // A refused dynamic call of a generic method tells `noSuchMethod` the type arguments
    // that it has, and not the default ones, as in dart2js.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "_checkAndCall(f, ftype, obj, typeArgs, args, named, displayName) {\n",
        "_checkAndCall(f, ftype, obj, typeArgs, args, named, displayName, [defaults]) {\n  final written = typeArgs;\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "typeArguments: JS('!', '# || []', typeArgs),\n            isMethod: true,\n            failureMessage:",
        "typeArguments: JS('!', '# || []', written),\n            isMethod: true,\n            failureMessage:",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "      typeArgs = JS('!', '#._defaultTypeArgs', f);\n",
        "      typeArgs = defaults ?? JS('!', '#._defaultTypeArgs', f);\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "  if (ftype != null && rti.isGenericFunctionType(ftype) && typeArgs == null) {\n",
        "  var defaults;\n  if (ftype != null && rti.isGenericFunctionType(ftype) && typeArgs == null) {\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "    typeArgs = getMethodDefaultTypeArgs(obj, symbol);\n",
        "    defaults = getMethodDefaultTypeArgs(obj, symbol);\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "  return _checkAndCall(f, ftype, obj, typeArgs, args, named, displayName);\n",
        "  return _checkAndCall(\n      f, ftype, obj, typeArgs, args, named, displayName, defaults);\n",
    ),
    // Two names of the functions of Dart throw when they are read.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "  var f = obj != null ? JS('', '#[#]', obj, symbol) : null;\n",
        r##"  var f = JS<bool>('!', '# == null || typeof # == "function" && (# == "caller" || # == "arguments")',
              obj, obj, symbol, symbol) &&
          (obj == null || !isJsInterop(obj))
      ? null
      : JS('', '#[#]', obj, symbol);
"##,
    ),
    // The call of a member of a JavaScript object (JS158, with `dload`),
    // asked before the property is read (a getter of the object would run)
    // and only after the method of a Dart object is not found. The object may
    // be one of a native class that the runtime did not find among the
    // globals (`native_class_by_tag`), which has the members of that class.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"  var f = JS<bool>('!', '# == null || typeof # == "function" && (# == "caller" || # == "arguments")',
              obj, obj, symbol, symbol) &&
          (obj == null || !isJsInterop(obj))
      ? null
      : JS('', '#[#]', obj, symbol);
  var ftype = getMethodType(obj, symbol);
"##,
        r##"  var ftype = getMethodType(obj, symbol);
  if (ftype == null && !_jsInstanceOf(obj, Object) && isJsInterop(obj)) {
    if (JS_GET_FLAG('WEB_PEERS') &&
        JS<bool>('!', '#(#) != null', _nativeClassByTag, obj) &&
        !isJsInterop(obj)) {
      return callMethod(obj, name, typeArgs, args, named, displayName);
    }
    if (named != null ||
        !_foreignMember(symbol, 4, JS<int>('!', '#.length', args))) {
      return noSuchMethod(
          obj,
          InvocationImpl(displayName, JS<List<Object?>>('!', '#', args),
              namedArguments: named,
              typeArguments: JS('!', '# || []', typeArgs),
              isMethod: true));
    }
    typeArgs = null;
  }
  var f = JS<bool>('!', '# == null || typeof # == "function" && (# == "caller" || # == "arguments")',
              obj, obj, symbol, symbol) &&
          (obj == null || !isJsInterop(obj))
      ? null
      : JS('', '#[#]', obj, symbol);
"##,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "      var value = JS('', '#.#', obj, f);\n",
        "      var value = JS('', 'Object.prototype.hasOwnProperty.call(Object.getPrototypeOf(#), #) ? #[#] : void 0', obj, f, obj, f);\n",
    ),
    // A function of JavaScript may come from another page, whose `Function` is
    // not this one. The development profile has the same correction.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "  if (!JS<bool>('!', '# instanceof Function', f)) {\n",
        "  if (!JS<bool>('!', 'typeof # == \"function\"', f)) {\n",
    ),
    // A dynamic call of a field of a Dart object, or of a getter of a list, that
    // holds a function of JavaScript does not pass that object as `this`, as in
    // dart2js. Only a program that may have such a function pays for it. The
    // objects of JavaScript, the browser's among them, are still passed. A call
    // without `this` does not read the property `apply`, which may be the
    // function's own. In development the DDC's own call
    // passes every object, like its typed one.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "    return JS('', '#.apply(#, #)', f, obj, args);\n  }\n\n  // Apply type arguments if needed.\n",
        r##"    if (JS<bool>('!', '# === void 0', obj)) return JS('', '#(...#)', f, args);
    if (JS_GET_FLAG('JAVASCRIPT_FUNCTIONS') &&
        JS<bool>('!', '(# instanceof # || Array.isArray(#))', obj, JS_CLASS_REF(Object), obj)) {
      return JS('', '#(...#)', f, args);
    }
    return JS('', '#.apply(#, #)', f, obj, args);
  }

  // Apply type arguments if needed.
"##,
    ),
    // `dart:developer` in production, as in the `developer_patch.dart` of
    // dart2js (3.6.2 and 3.14.5): `inspect` and `log` print nothing, an
    // extension is registered without a debugger attached (twice is an error),
    // and `Timeline` does nothing where the host has no User Timing API. The
    // hooks of `package:dwds` serve only the development profile. `debugger`
    // and the arguments of a `Timeline` event stay as they are: there, dart2js
    // calls a JavaScript function that does not exist and loses the arguments.
    (
        None,
        DEVELOPER,
        r#"Object? inspect(Object? object) {
  // Note: this log level does not show up by default in Chrome.
  // This is used for communication with the debugger service.
  JS('', 'console.debug("dart.developer.inspect", #)', object);
"#,
        "Object? inspect(Object? object) {\n",
    ),
    (None, DEVELOPER, LOG, "  // Nothing, as in dart2js.\n}"),
    (
        None,
        DEVELOPER,
        r#"  if (!_debuggerAttached) {
    if (!_issuedRegisterExtensionWarning) {
      var message = 'registerExtension() $_developerSupportWarning';
      JS('', 'console.warn(#)', message);
      _issuedRegisterExtensionWarning = true;
    }
    return;
  }
  // TODO(46377) Update this check when we have a documented API for DDC apps.
  if (JS<bool>('!', r'!!#.$emitRegisterEvent', dart.global_)) {
    _extensions[method] = handler;
    // See hooks assigned by package:dwds:
    // https://github.com/dart-lang/webdev/blob/de05cf9fbbfe088be74bb61df4a138289a94d902/dwds/web/client.dart#L223
    JS('', r'#.$emitRegisterEvent(#)', dart.global_, method);
  }
}"#,
        "  _extensions[method] = handler;\n}",
    ),
    (
        None,
        DEVELOPER,
        "bool get extensionStreamHasListener => _debuggerAttached;",
        "bool get extensionStreamHasListener => false;",
    ),
    (
        None,
        DEVELOPER,
        "bool _isDartStreamEnabled() {\n  return true;\n}",
        r#"bool _isDartStreamEnabled() => _hasUserTiming;

final bool _hasUserTiming = JS<bool>(
    '!',
    '((p) => p instanceof Object && p.measure != null && p.mark != null && p.clearMeasures != null && p.clearMarks != null)(#.performance)',
    dart.global_);"#,
    ),
    // `JSArray.addAll` of a JavaScript array: the `for`-in of the runtime
    // walks it natively, with no test of the length, so `list.addAll(list)`
    // never ended. `_addAllFromArray` of the `JSArray` of dart2js 3.14.5: the
    // number of elements is read once and a list added to itself throws.
    (
        None,
        "_internal/js_dev_runtime/private/js_array.dart",
        "  void addAll(Iterable<E> collection) {\n    int i = this.length;\n    checkGrowable('addAll');\n",
        r#"  void addAll(Iterable<E> collection) {
    int i = this.length;
    checkGrowable('addAll');
    if (JS<bool>('!', 'Array.isArray(#)', collection)) {
      int end = JS<int>('!', '#.length', collection);
      if (end == 0) return;
      if (identical(this, collection)) throw ConcurrentModificationError(this);
      for (int k = 0; k < end; k++) {
        JS('void', '#.push(#[#])', this, collection, k);
      }
      return;
    }
"#,
    ),
    // The named parameters of a dynamic call are checked against two plain
    // objects keyed by name. A parameter named after a member of
    // `Object.prototype` (`toString`, `constructor`, `hasOwnProperty`…) broke
    // it: `{}` inherits those keys, so `#[name]` found the prototype's
    // function instead of the parameter's type, and an own property named
    // `hasOwnProperty` hid the method. The objects have no prototype now, so
    // `name in o` and `o[name]` see only the parameters, and the call's own
    // arguments are asked through `Object.prototype.hasOwnProperty`. The DDC
    // fails the same way; the development profile has the same correction
    // (`patch_dart_sdk`).
    (
        None,
        "_internal/js_shared/lib/rti.dart",
        "  var requiredNamed = JS('=Object', '{}');\n  var optionalNamed = JS('=Object', '{}');\n",
        "  var requiredNamed = JS('=Object', 'Object.create(null)');\n  var optionalNamed = JS('=Object', 'Object.create(null)');\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "JS<bool>('!', '#.hasOwnProperty(#) || #.hasOwnProperty(#)',\n          requiredNamed, name, optionalNamed, name)",
        "JS<bool>('!', '# in # || # in #', name, requiredNamed, name,\n          optionalNamed)",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "JS<bool>('!', '#.hasOwnProperty(#)', namedActuals, name)",
        "JS<bool>('!', 'Object.prototype.hasOwnProperty.call(#, #)',\n                namedActuals, name)",
    ),
    // `WeakReference` and `Finalizer` where JavaScript has no `WeakRef` or no
    // `FinalizationRegistry`, which the DDC's patch uses without asking: what
    // the `core_patch.dart` of dart2js does (3.6.2 and 3.14.5). The reference keeps its
    // target, legal because collection is never guaranteed, and the finalizer
    // never calls back. The development profile has the same correction
    // (`patch_dart_sdk`).
    (
        None,
        "_internal/js_dev_runtime/patch/core_patch.dart",
        "JS('!', 'new WeakRef(#)', object)",
        r#"JS<bool>('!', 'typeof WeakRef == "function"')
            ? JS('!', 'new WeakRef(#)', object)
            : JS('!', '({deref: () => #})', object)"#,
    ),
    (
        None,
        "_internal/js_dev_runtime/patch/core_patch.dart",
        "_registry = JS(",
        r#"_registry = JS<bool>('!', 'typeof FinalizationRegistry != "function"')
            ? JS('!', '({register() {}, unregister() {}})')
            : JS("#,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/js_helper.dart",
        "Error diagnoseIndexError(indexable, int index) {\n  int length = indexable.length;",
        "Error diagnoseIndexError(indexable, int index) {\n  int length = JS('int', '#.length', indexable);",
    ),
    // Two instantiations of the same generic function with the same type
    // arguments are equal (`JSFunction.==` compares `_originalFn` and the
    // canonical list `_typeArgs`), but each one had the `identityHashCode` of
    // its wrapper, so a set kept both (JS343). The hash is now that of the
    // function and of the list. The development profile has the same
    // correction (`patch_dart_sdk`).
    (
        None,
        "_internal/js_dev_runtime/private/interceptors.dart",
        r##"  get hashCode {
    var boundObj = JS<Object?>('', '#._boundObject', this);
    if (boundObj == null) return identityHashCode(this);
"##,
        r##"  get hashCode {
    var originalFn = JS<Object?>('', '#._originalFn', this);
    if (originalFn != null) {
      int hash = (17 * 31 + originalFn.hashCode) & 0x1fffffff;
      return (hash * 31 +
              identityHashCode(JS<Object>('!', '#._typeArgs', this))) &
          0x1fffffff;
    }
    var boundObj = JS<Object?>('', '#._boundObject', this);
    if (boundObj == null) return identityHashCode(this);
"##,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/string_helper.dart",
        "    var substr = receiver.substring(startIndex);\n    return other.allMatches(substr).isNotEmpty;",
        "    var substr = receiver.substring(startIndex);\n    return (other as Pattern).allMatches(substr).isNotEmpty;",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/interceptors.dart",
        r##"  static final _nullError = RegExp(r"^Cannot read property '(.+)' of null$");
  static final _notAFunction = RegExp(r"^(.+) is not a function$");
  static final _extensionName = RegExp(r"^Symbol\(dartx\.(.+)\)$");
  static final _privateName = RegExp(r"^Symbol\((_.+)\)$");

  String? _fieldName(String message) {
    RegExpMatch? match = _nullError.firstMatch(message);
    if (match == null) return null;
    String name = match[1]!;
    match = _extensionName.firstMatch(name) ?? _privateName.firstMatch(name);
    return match != null ? match[1] : name;
  }

  String? _functionCallTarget(String message) {
    var match = _notAFunction.firstMatch(message);
    return match != null ? match[1] : null;
  }

  String dartStack() {
    var stack = super.dartStack();
    // Strip TypeError from first line.
    stack = toString() + '\n' + stack.split('\n').sublist(1).join('\n');
    return stack;
  }"##,
        r##"  String? _fieldName(String message) {
    Object? match = JS('', 'new RegExp(#).exec(#)', r"^Cannot read property '(.+)' of null$", message);
    if (match == null) return null;
    String name = JS('String', '#[1]', match);
    match = JS<Object?>('', 'new RegExp(#).exec(#)', r"^Symbol\(dartx\.(.+)\)$", name) ??
        JS<Object?>('', 'new RegExp(#).exec(#)', r"^Symbol\((_.+)\)$", name);
    return match != null ? JS('String', '#[1]', match) : name;
  }

  String? _functionCallTarget(String message) {
    Object? match = JS('', 'new RegExp(#).exec(#)', r"^(.+) is not a function$", message);
    return match != null ? JS('String', '#[1]', match) : null;
  }

  String dartStack() {
    var stack = super.dartStack();
    // Strip TypeError from first line.
    stack = toString() + '\n' + JS<String>('!', r'#.split("\n").slice(1).join("\n")', stack);
    return stack;
  }"##,
    ),
    // The JavaScript error that carries a thrown Dart object has an empty
    // `name`, as the wrapper of dart2js (`initializeExceptionWrapper`): the
    // browser then writes no `Error` line at the top of `stack`, the text of
    // a `StackTrace`, and `String(error)` is the text of the Dart object.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        "      constructor(error) {\n        super();\n        if (error == null) error = #;",
        "      constructor(error) {\n        super();\n        this.name = \"\";\n        if (error == null) error = #;",
    ),
    // Its `constructor` is `Error` too, and not a class of the runtime with a
    // minified name: error monitors group what the page reports by that name.
    // The property stays a value that the page may write, as in every `Error`.
    (
        Some("DARTFORGE_JSPROD_ERROR_CONSTRUCTOR"),
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        "'''class DartError extends Error {\n",
        "'''((c) => (c.prototype.constructor = Error, c))(class DartError extends Error {\n",
    ),
    (
        Some("DARTFORGE_JSPROD_ERROR_CONSTRUCTOR"),
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        "        return #(this[#]);\n      }\n    }''',\n",
        "        return #(this[#]);\n      }\n    })''',\n",
    ),
    (
        Some("DARTFORGE_JSPROD_ERROR_CONSTRUCTOR"),
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        "'''class RethrownDartError extends # {\n",
        "'''((c) => (c.prototype.constructor = Error, c))(class RethrownDartError extends # {\n",
    ),
    (
        Some("DARTFORGE_JSPROD_ERROR_CONSTRUCTOR"),
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        "#(this[#]) + \"\\\\n\";\n      }\n    }''',\n",
        "#(this[#]) + \"\\\\n\";\n      }\n    })''',\n",
    ),
    // `getThrown` (live in every program with a `catch`) recognizes a stack
    // overflow by `message.contains('call stack')`: `String.contains` takes a
    // `Pattern`, and its generic path kept `allMatches` with the match
    // iterables, `Iterable` and `StringBuffer`. The argument is a literal
    // string: the JavaScript `includes` is the same test.
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        "          error) &&\n      message.contains('call stack')) {",
        "          error) &&\n      JS<bool>('!', '#.includes(#)', message, 'call stack')) {",
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        "          error) &&\n      message.contains('too much recursion')) {",
        "          error) &&\n      JS<bool>('!', '#.includes(#)', message, 'too much recursion')) {",
    ),
    // `getReifiedType` (behind `Object.toString` and `runtimeType`) calls
    // `getRtiForRecord` for a `RecordImpl`, which keeps `_Universe.bind`, the
    // binding rtis and `StringBuffer` in programs without records. As a
    // getter of `RecordImpl`, the computation lives only where a record is
    // created.
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/ddc_runtime/rtti.dart",
        "      if (_jsInstanceOf(obj, RecordImpl)) return getRtiForRecord(obj);",
        "      if (_jsInstanceOf(obj, RecordImpl)) {\n        return JS<RecordImpl>('!', '#', obj)._reifiedRti;\n      }",
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/ddc_runtime/records.dart",
        "  @override\n  String toString() => _toString(false);\n",
        "  @override\n  String toString() => _toString(false);\n\n  /// The rti of this record, for `getReifiedType`.\n  Object get _reifiedRti => getRtiForRecord(this);\n",
    ),
    // `_rtiToString` (behind `Object.toString` and every type error) cut the
    // library prefix of an interface name with `String.indexOf`, whose
    // `Pattern` path kept `JSSyntaxRegExp`, `matchAsPrefix` and `StringMatch`
    // alive. The separator is a `String`: `_Utils.stringIndexOf` is the same
    // JavaScript `indexOf`.
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_shared/lib/rti.dart",
        "      name = name.substring(name.indexOf(Recipe.librarySeparatorString) + 1);",
        "      name = _Utils.substring(name,\n          _Utils.stringIndexOf(name, Recipe.librarySeparatorString, 0) + 1, name.length);",
    ),
    // The type parameters of a generic function type print as on the VM
    // (`TypeParameter::CanonicalNameCString`): `Y0`, `Y1`… and, inside
    // `n` enclosing type parameters, `F<n>Y0`…, where `dart2js` and DDC
    // print `T<n + 1>`.
    (
        None,
        "_internal/js_shared/lib/rti.dart",
        "      genericContext.add('T${offset + i}');\n",
        "      genericContext.add(offset == 0 ? 'Y${i - 1}' : 'F${offset}Y${i - 1}');\n",
    ),
    // `_rtiToString` grows and reads the generic context, a `List<String>`
    // it owns, with the checked list operations: `add` kept `checkGrowable`
    // and `UnsupportedError`, `[]` kept `diagnoseIndexError` and
    // `IndexError` in every program. The indices are in range by
    // construction; the JavaScript `push` and index are the same operations.
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_shared/lib/rti.dart",
        "      genericContext.add(offset == 0 ? 'Y${i - 1}' : 'F${offset}Y${i - 1}');",
        "      JS('', '#.push(#)', genericContext,\n          offset == 0 ? 'Y${i - 1}' : 'F${offset}Y${i - 1}');",
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_shared/lib/rti.dart",
        "      typeParametersText += genericContext[genericContext.length - 1 - i];",
        "      typeParametersText += JS<String>(\n          'String', '#[#]', genericContext, genericContext.length - 1 - i);",
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_shared/lib/rti.dart",
        "    return context[context.length - 1 - index];",
        "    return JS<String>('String', '#[#]', context, context.length - 1 - index);",
    ),
    // `trackCall` (behind every `dload`/`dput`/`dsend`) samples dynamic
    // calls for the DDC debugger only when `dart.__trackProfile` is set, which
    // only the development loader's settings do: in the single production
    // file it is never set, and the sampler kept `_CallMethodRecord`, a list
    // and `getReifiedType` alive.
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/profile.dart",
        "trackCall(obj) {\n  if (JS<bool>('!', '!#', _trackProfile)) return;\n  int index = -1;\n  _totalCallRecords++;\n  if (_callMethodRecords.length == _callRecordSampleSize) {\n    // Ensure that each sample has an equal\n    // _callRecordSampleSize / _totalCallRecords chance of inclusion\n    // by choosing to include the new record in the sample the with the\n    // appropriate probability randomly evicting one of the existing records.\n    // Unfortunately we can't use the excellent Random.nextInt method defined\n    // by Dart from within this library.\n    index = JS<int>('!', 'Math.floor(Math.random() * #)', _totalCallRecords);\n    if (index >= _callMethodRecords.length) return; // don't sample\n  }\n  var record =\n      _CallMethodRecord(JS('', 'new Error()'), dart.getReifiedType(obj));\n  if (index == -1) {\n    _callMethodRecords.add(record);\n  } else {\n    _callMethodRecords[index] = record;\n  }\n}\n",
        "trackCall(obj) {}\n",
    ),
    // `InvocationImpl` (every failed dynamic call) built its named arguments
    // with `Map.unmodifiable(Map.fromIterable(…))`: both go through the
    // `LinkedHashMap` factory, which keeps `CustomHashMap`, `IdentityMap` and
    // the `fromIterable` filling alive. A literal map wrapped in the same
    // `UnmodifiableMapView` has the same keys, order and type.
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "    return Map.unmodifiable(Map.fromIterable(getOwnPropertyNames(namedArgs),\n        key: _dartSymbol, value: (k) => JS('', '#[#]', namedArgs, k)));",
        "    var map = <Symbol, dynamic>{};\n    for (var k in getOwnPropertyNames(namedArgs)) {\n      map[_dartSymbol(k)] = JS('', '#[#]', namedArgs, k);\n    }\n    return UnmodifiableMapView<Symbol, dynamic>(map);",
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/ddc_runtime/runtime.dart",
        "import 'dart:async';\n",
        "import 'dart:async';\nimport 'dart:collection' show UnmodifiableMapView;\n",
    ),
    // Hot restart (`dart.hotRestart`, the development loader's) resets the
    // lazy fields through closures each field records on first use, and the
    // debugger settings (`ddcSettings`) only turn on `trackProfile`: the
    // single production file never restarts nor profiles.
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"  // Tracks if these local variables have been saved so they can be restored
  // after a hot restart.
  let savedLocals = false;
  $desc.get = function() {
    if (init == null) return value;
    if (final && initialized) $throwLateInitializationError($name);
    if (!savedLocals) {
      // Record the field on first execution so we can reset it later if
      // needed (hot restart).
      $resetFields.push(() => {
        init = initializer;
        value = null;
        savedLocals = false;
        initialized = false;
      });
      savedLocals = true;
    }
"##,
        r##"  $desc.get = function() {
    if (init == null) return value;
    if (final && initialized) $throwLateInitializationError($name);
"##,
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"  if (setter != null) {
    $desc.set = function(x) {
      if (!savedLocals) {
        $resetFields.push(() => {
          init = initializer;
          value = null;
          savedLocals = false;
          initialized = false;
        });
        savedLocals = true;
      }
      init = null;"##,
        r##"  if (setter != null) {
    $desc.set = function(x) {
      init = null;"##,
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/ddc_runtime/runtime.dart",
        r##"    // These settings must be configured before the application starts so that
    // user code runs with the correct configuration.
    let settings = 'ddcSettings' in globalState ? globalState.ddcSettings : {};

    $trackProfile(
        'trackProfile' in settings ? settings.trackProfile : false);

"##,
        // Not empty: the fresh-list proof reverses each patch to recognize
        // the canonical source (`original_if_current_patch`).
        r##"    // Production: no ddcSettings (the development loader's).

"##,
    ),
    // `_applyExtension` refuses to install a class onto the JavaScript
    // `Object`, with a warning. `registerExtension` passes `global[name]`
    // for the names of the SDK's `@Native` classes, never `Object`; only
    // `applyExtension` (a native object's constructor) and
    // `applyExtensionForTesting` can pass it, and the check moves there.
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        "  if (JS('!', '# === #.Object', jsType, global_)) {\n    var extName = JS<String>('!', '#.name', dartExtType);\n    _warn(\n        \"Attempting to install properties from non-Object type '$extName' onto the native JS Object.\");\n    return;\n  }\n",
        "  // Production: `_ontoObject` checks the JavaScript `Object` in the callers\n  // that can pass it.\n",
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        "  var jsType = JS('', '#.constructor', nativeObject);\n  _applyExtension(jsType, dartExtType);\n",
        "  var jsType = JS('', '#.constructor', nativeObject);\n  if (_ontoObject(jsType, dartExtType)) return;\n  _applyExtension(jsType, dartExtType);\n}\n\n/// `_applyExtension`'s refusal to install a class onto the JavaScript\n/// `Object` (production: only these callers can pass it).\nbool _ontoObject(jsType, dartExtType) {\n  if (jsType == null) return false;\n  if (JS<Object?>('', '#.prototype', jsType) == null) return false;\n  if (JS('!', '# === #', dartExtType, JS_CLASS_REF(Object))) return false;\n  if (JS('!', '# === #.Object', jsType, global_)) {\n    var extName = JS<String>('!', '#.name', dartExtType);\n    _warn(\n        \"Attempting to install properties from non-Object type '$extName' onto the native JS Object.\");\n    return true;\n  }\n  return false;\n",
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        "applyExtensionForTesting(name) {\n  var dartExtType = JS('', '#.get(#)', _extensionMap, name);\n  var jsType = JS('', '#[#]', global_, name);\n  _applyExtension(jsType, dartExtType);\n",
        "applyExtensionForTesting(name) {\n  var dartExtType = JS('', '#.get(#)', _extensionMap, name);\n  var jsType = JS('', '#[#]', global_, name);\n  if (_ontoObject(jsType, dartExtType)) return;\n  _applyExtension(jsType, dartExtType);\n",
    ),
    // `_installProperties` copies `Object`'s members onto the JavaScript
    // prototype and then each subclass's, redefining the overridden ones
    // (`toString`, the `runtimeType` getter) with other attributes. V8 turns
    // a prototype whose property is reconfigured into a dictionary, and
    // nothing turns the prototypes of `Number` and `String` back (only an
    // inline cache on an object receiver does that, and their receivers are
    // primitives): every extension method call on a number or a string
    // became a slow lookup. The members are collected on a fresh object and
    // defined once each.
    (
        Some("DARTFORGE_JSPROD_FAST_PROTOTYPES"),
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        "  _installProperties(\n      jsProto, dartExtType, JS('', '#[#]', jsProto, _extensionType));\n",
        "  // Production: collected first, so that each member is defined once on\n  // `jsProto` (a redefinition makes V8 turn the prototype into a dictionary).\n  var staged = JS<Object>('!', 'Object.create(null)');\n  _installProperties(\n      staged, dartExtType, JS('', '#[#]', jsProto, _extensionType));\n  copyTheseProperties(jsProto, staged, getOwnPropertySymbols(staged));\n",
    ),
    // `dart.global` is `window`, `global` or `self`, the first that exists, or
    // `new Function('return this;')()`. The production file defines `self`
    // before anything else runs (`bundle.rs`), and it is the global object, as
    // in dart2js: a worker where a script has put another object in `window`
    // or `global` has the right one only there.
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/ddc_runtime/runtime.dart",
        "    var globalState = (typeof window != \"undefined\") ? window\n      : (typeof global != \"undefined\") ? global\n      : (typeof self != \"undefined\") ? self : null;\n    if (!globalState) {\n      // Some platforms (e.g., d8) do not define any of the above.  The\n      // following is a non-CSP safe way to access the global object:\n      globalState = new Function('return this;')();\n    }\n",
        "    var globalState = self; // Production: the file defines it first.\n",
    ),
    // DDC asks V8 for whole stack traces. dart2js leaves the limit of the page
    // (10 frames in V8): each error captures its stack when it is made, in a
    // time that grows with the frames.
    (
        Some("DARTFORGE_JSPROD_STACK_LIMIT"),
        "_internal/js_dev_runtime/private/ddc_runtime/runtime.dart",
        r#"    // By default, stack traces cutoff at 10.  Set the limit to Infinity for
    // better debugging.
    if (globalState.Error) {
      globalState.Error.stackTraceLimit = Infinity;
    }
"#,
        r#"    // Production: the stack trace limit is the one of the page.
"#,
    ),
    // `Error.safeToString` tests the primitives and strings and then calls
    // `_objectToString`, `Primitives.safeToString`, which runs the same
    // tests with the same results (`toString` of a number, `bool` or
    // `null`, `JSON.stringify` of a string) before describing an object:
    // the first copy of the tests goes.
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "core/errors.dart",
        "  static String safeToString(Object? object) {\n    if (object is num || object is bool || null == object) {\n      return object.toString();\n    }\n    if (object is String) {\n      return _stringToSafeString(object);\n    }\n    return _objectToString(object);\n  }\n",
        "  static String safeToString(Object? object) {\n    // Production: `_objectToString` runs the same tests.\n    return _objectToString(object);\n  }\n",
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "core/errors.dart",
        "  external static String _objectToString(Object object);\n",
        "  external static String _objectToString(Object? object);\n",
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/patch/core_patch.dart",
        "  static String _objectToString(Object object) {\n    return Primitives.safeToString(object);\n  }\n",
        "  static String _objectToString(Object? object) {\n    return Primitives.safeToString(object);\n  }\n",
    ),
    // `getInterceptorForRti` gives every branch a class (`Null`, the two
    // number classes, `Function` or `JavaScriptFunction`, the prototype's
    // extension type or `LegacyJavaScriptObject`): its final throw for a
    // missing one is never reached.
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/ddc_runtime/rtti.dart",
        "  if (classRef == null) throw 'Unknown interceptor for object: ($obj)';\n  return JS<Object>('!', '#.prototype', classRef);\n",
        "  // Production: every branch above gives a class.\n  return JS<Object>('!', '#.prototype', classRef);\n",
    ),
    // With `Object`'s `dartx.toString` forwarding to the JavaScript
    // `toString` (`module.rs::object_member_forwarders`), a tear-off through
    // the symbol would bind the forwarder; for a Dart object it binds the
    // JavaScript `toString` instead, the method every other tear-off of
    // `toString` binds, so that the tear-offs stay equal.
    (
        Some("DARTFORGE_JSPROD_TOSTRING_FORWARDER"),
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "  if (obj == null ||\n      JS<bool>('!', '#[#] !== void 0', obj, extensionSymbol('toString'))) {\n    // The bind helper can handle finding the toString method for null or Dart\n    // Objects.\n    return bind(obj, extensionSymbol('toString'), null);\n  }\n",
        "  if (obj == null ||\n      JS<bool>('!', '#[#] !== void 0 && !(# instanceof #)', obj,\n          extensionSymbol('toString'), obj, JS_CLASS_REF(Object))) {\n    // Production: a Dart object binds its JavaScript `toString`.\n    return bind(obj, extensionSymbol('toString'), null);\n  }\n",
    ),
    // `bind` takes the type of a tear-off from the signature table of `holder`, which is
    // the class of the object, and for `super.name` the superclass: the class of the
    // object may have another method of the name.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "bind(obj, name, method) {\n  if (obj == null) obj = jsNull;",
        "bind(obj, name, method, [providedType, holder]) {\n  if (obj == null) obj = jsNull;",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "  var methodType = getMethodType(obj, name);\n  // Native JavaScript methods",
        "  if (holder == null) holder = getTypeSignatureContainer(obj);\n  var methods = getMethods(holder);\n  var methodType = providedType ??\n      (methods == null\n          ? null\n          : rtiFromSignature(obj, JS<Object?>('', '#[#]', methods, name)));\n  // Native JavaScript methods",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "      // they are needed for a dynamic call.\n      var defaultTypeArgs = getMethodDefaultTypeArgs(obj, name);\n      JS('', '#._defaultTypeArgs = #', f, defaultTypeArgs);\n    }\n    JS('', '#[#] = #', f, JS_GET_NAME(JsGetName.SIGNATURE_NAME), methodType);",
        "      // they are needed for a dynamic call.\n      var defaultTypeArgs = rtiFromSignature(\n          obj, JS<Object?>('', '#[#]', getMethodsDefaultTypeArgs(holder), name));\n      JS('', '#._defaultTypeArgs = #', f, defaultTypeArgs);\n    }\n    JS('', '#[#] = #', f, JS_GET_NAME(JsGetName.SIGNATURE_NAME), methodType);",
    ),
    // A tear-off whose type is the same for every method of that name gets it from the
    // call (`dart.tbind(o, "m", T)`, `emit_js`'s typed bind), and the name needs no
    // signature entry.
    (
        Some("DARTFORGE_JSPROD_TYPED_BIND"),
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "/// Binds the `call` method of an interface type, handling null.\n",
        "/// The tear-off of the method `name` of `obj`, of type `type`.\ntbind(obj, name, type) => bind(obj, name, null, type);\n\n/// Binds the `call` method of an interface type, handling null.\n",
    ), // `Object.hash` dispatches on how many arguments it got (a sentinel
    // default for each omitted one), which keeps every arity and every
    // `SystemHash.hashN` alive. One function per arity, called directly by
    // the production profile at each call site
    // (`Ctx::arity_specialization`); the original stays for tear-offs.
    // `strSafe` (the interpolation of a number) calls the number's Dart
    // `toString` through its extension symbol and throws an `ArgumentError`
    // when the result is not a `String`, which a number's never is not: the
    // error path, the installed `toString` and with them the universal
    // `toString` stayed in every program that interpolates an `int`.
    // `strNum` is `JSNumber.toString` itself, called directly by the
    // production profile for a non-nullable `int`, `double` or `num`.
    (
        Some("DARTFORGE_JSPROD_STR_PRIMITIVES"),
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "/// Helper method for `.noSuchMethod` used when the receiver isn't statically\n",
        "/// `JSNumber.toString` of a number (the production profile's interpolation\n/// of a non-nullable `int`, `double` or `num`).\n@notNull\nString strNum(@notNull num n) =>\n    JS<String>('!', '# === 0 && 1 / # < 0 ? \"-0.0\" : \"\" + #', n, n, n);\n\n/// Helper method for `.noSuchMethod` used when the receiver isn't statically\n",
    ),
    // `>>` by a literal count (`emit_js`'s literal shifts) needs the receiver
    // twice: the body of `JSNumber.>>` for a count up to 31 as a function.
    (
        Some("DARTFORGE_JSPROD_LITERAL_SHIFTS"),
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "/// Helper method for `.noSuchMethod` used when the receiver isn't statically\n",
        "/// `JSNumber.>>` of `n` by a `count` from 0 to 31 (the production\n/// profile's shifts by a literal count).\n@notNull\nint shrCount(@notNull int n, @notNull int count) =>\n    JS<int>('!', '# > 0 ? # >>> # : (# >> #) >>> 0', n, n, count, n, count);\n\n/// Helper method for `.noSuchMethod` used when the receiver isn't statically\n",
    ),
    // `print` converts its argument with the interpolation's generic
    // `dart.str`, whose `toString` reaches every class. The conversion moves
    // to the call site (`emit_js`'s print specialization calls `_printLine`
    // with the argument converted as an interpolation would, by its static
    // type); `print` itself stays for tear-offs.
    (
        Some("DARTFORGE_JSPROD_PRINT_LINE"),
        "core/print.dart",
        "void print(Object? object) {\n  String line = \"$object\";\n  var toZone = printToZone;",
        "void print(Object? object) {\n  _printLine(\"$object\");\n}\n\n/// `print` of a line already converted (the production profile's call\n/// sites of `print`).\nvoid _printLine(String line) {\n  var toZone = printToZone;",
    ),
    // Positional class type variables (`Ctx::positional_type_variables`):
    // the production profile names a class type variable by its position
    // (`C.0`) and leaves the substitution entries out of the rti rules.
    // `evalTypeVariable` derives them: in an environment of class `C` the
    // variable `k` is the type argument `k + 1`, and in a subclass it is the
    // `k`-th argument of the subclass's `C` supertype entry, which is what
    // the left-out entry held (`module.rs::emit_rules_with` builds both
    // from the same arguments).
    (
        Some("DARTFORGE_JSPROD_POSITIONAL_TYPE_VARIABLES"),
        "_internal/js_shared/lib/rti.dart",
        "    String interfaceName = Rti._getInterfaceName(environment);\n    var rule = _Universe.findRule(universe, interfaceName);\n    assert(rule != null);\n    String? recipe = TypeRule.lookupTypeVariable(rule, name);\n",
        "    String interfaceName = Rti._getInterfaceName(environment);\n    String? recipe = _positionalTypeVariable(universe, interfaceName, name);\n",
    ),
    (
        Some("DARTFORGE_JSPROD_POSITIONAL_TYPE_VARIABLES"),
        "_internal/js_shared/lib/rti.dart",
        "/// Represents the set of supertypes and type variable bindings for a given\n/// target type. The target type itself is not stored on the [TypeRule].\nclass TypeRule {\n",
        "/// The recipe of the class type variable `name`, written `C.k` with `k`\n/// its position among the type parameters of `C` (the production profile's\n/// recipes), in an environment of class `interfaceName`.\n/// A class recipe has no period (`|h`, `lib|C`), so the name splits in two.\nString? _positionalTypeVariable(\n    Object? universe, String interfaceName, String name) {\n  var parts = JS('', '#.split(\".\")', name);\n  return JS('', '#[0] === # ? \"\" + (+#[1] + 1) : #[#[0]]?.[#[1]]', parts,\n      interfaceName, parts, _Universe.findRule(universe, interfaceName), parts,\n      parts);\n}\n\n/// Represents the set of supertypes and type variable bindings for a given\n/// target type. The target type itself is not stored on the [TypeRule].\nclass TypeRule {\n",
    ),
    // `_isSubtype` tests the kind of `t` against the function kinds through
    // two constants of their own, equal to `kindFunction` and
    // `kindGenericFunction`: when no function type is ever the target of a
    // subtype test (closure types are only ever the `s` side), the
    // production world folds exactly those two tests, and with them
    // `_isFunctionSubtype` (`dartforge_world::Constants::set_without_function_targets`).
    //
    // The parser reads a function type followed by type arguments as a
    // generic function type through a constant of its own, equal to
    // `kindFunction`: when no generic function type exists, the world folds
    // that `case` and with it the substitution of generic function types
    // (`dartforge_world::Constants::set_without_generic_functions`).
    (
        None,
        "_internal/js_shared/lib/rti.dart",
        "  static const int kindGenericFunctionParameter = 14;\n",
        "  static const int kindGenericFunctionParameter = 14;\n  static const int kindFunctionTarget = kindFunction;\n  static const int kindGenericFunctionTarget = kindGenericFunction;\n  static const int kindGenericFunctionHead = kindFunction;\n",
    ),
    (
        Some("DARTFORGE_JSPROD_GENERIC_FUNCTIONS_GATE"),
        "_internal/js_shared/lib/rti.dart",
        "      switch (Rti._getKind(base)) {\n        case Rti.kindFunction:\n          push(\n              stack,\n              _Universe._lookupGenericFunctionRti(",
        "      switch (Rti._getKind(base)) {\n        case Rti.kindGenericFunctionHead:\n          push(\n              stack,\n              _Universe._lookupGenericFunctionRti(",
    ),
    (
        Some("DARTFORGE_JSPROD_FUNCTION_TARGETS_GATE"),
        "_internal/js_shared/lib/rti.dart",
        "  if (tKind == Rti.kindGenericFunction) {\n    if (isJsFunctionType(s)) return true;\n",
        "  if (tKind == Rti.kindGenericFunctionTarget) {\n    if (isJsFunctionType(s)) return true;\n",
    ),
    (
        Some("DARTFORGE_JSPROD_FUNCTION_TARGETS_GATE"),
        "_internal/js_shared/lib/rti.dart",
        "  if (tKind == Rti.kindFunction) {\n    if (isJsFunctionType(s)) return true;\n",
        "  if (tKind == Rti.kindFunctionTarget) {\n    if (isJsFunctionType(s)) return true;\n",
    ),
    (
        Some("DARTFORGE_JSPROD_HASH_ARITY"),
        "core/object.dart",
        "final int _hashSeed = identityHashCode(Object);\n",
        r##"final int _hashSeed = identityHashCode(Object);

// `Object.hash` by number of arguments: the production profile calls these
// directly (`emit_js`'s arity specialization), so the other arities and
// their `SystemHash` combinations are not reached.
int _hash2(Object? o1, Object? o2) =>
    SystemHash.hash2(o1.hashCode, o2.hashCode, _hashSeed);
int _hash3(Object? o1, Object? o2, Object? o3) =>
    SystemHash.hash3(o1.hashCode, o2.hashCode, o3.hashCode, _hashSeed);
int _hash4(Object? o1, Object? o2, Object? o3, Object? o4) =>
    SystemHash.hash4(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, _hashSeed);
int _hash5(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5) =>
    SystemHash.hash5(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, _hashSeed);
int _hash6(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6) =>
    SystemHash.hash6(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, _hashSeed);
int _hash7(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6, Object? o7) =>
    SystemHash.hash7(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, o7.hashCode, _hashSeed);
int _hash8(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6, Object? o7, Object? o8) =>
    SystemHash.hash8(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, o7.hashCode, o8.hashCode, _hashSeed);
int _hash9(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6, Object? o7, Object? o8, Object? o9) =>
    SystemHash.hash9(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, o7.hashCode, o8.hashCode, o9.hashCode, _hashSeed);
int _hash10(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6, Object? o7, Object? o8, Object? o9, Object? o10) =>
    SystemHash.hash10(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, o7.hashCode, o8.hashCode, o9.hashCode, o10.hashCode, _hashSeed);
int _hash11(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6, Object? o7, Object? o8, Object? o9, Object? o10, Object? o11) =>
    SystemHash.hash11(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, o7.hashCode, o8.hashCode, o9.hashCode, o10.hashCode, o11.hashCode, _hashSeed);
int _hash12(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6, Object? o7, Object? o8, Object? o9, Object? o10, Object? o11, Object? o12) =>
    SystemHash.hash12(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, o7.hashCode, o8.hashCode, o9.hashCode, o10.hashCode, o11.hashCode, o12.hashCode, _hashSeed);
int _hash13(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6, Object? o7, Object? o8, Object? o9, Object? o10, Object? o11, Object? o12, Object? o13) =>
    SystemHash.hash13(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, o7.hashCode, o8.hashCode, o9.hashCode, o10.hashCode, o11.hashCode, o12.hashCode, o13.hashCode, _hashSeed);
int _hash14(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6, Object? o7, Object? o8, Object? o9, Object? o10, Object? o11, Object? o12, Object? o13, Object? o14) =>
    SystemHash.hash14(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, o7.hashCode, o8.hashCode, o9.hashCode, o10.hashCode, o11.hashCode, o12.hashCode, o13.hashCode, o14.hashCode, _hashSeed);
int _hash15(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6, Object? o7, Object? o8, Object? o9, Object? o10, Object? o11, Object? o12, Object? o13, Object? o14, Object? o15) =>
    SystemHash.hash15(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, o7.hashCode, o8.hashCode, o9.hashCode, o10.hashCode, o11.hashCode, o12.hashCode, o13.hashCode, o14.hashCode, o15.hashCode, _hashSeed);
int _hash16(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6, Object? o7, Object? o8, Object? o9, Object? o10, Object? o11, Object? o12, Object? o13, Object? o14, Object? o15, Object? o16) =>
    SystemHash.hash16(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, o7.hashCode, o8.hashCode, o9.hashCode, o10.hashCode, o11.hashCode, o12.hashCode, o13.hashCode, o14.hashCode, o15.hashCode, o16.hashCode, _hashSeed);
int _hash17(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6, Object? o7, Object? o8, Object? o9, Object? o10, Object? o11, Object? o12, Object? o13, Object? o14, Object? o15, Object? o16, Object? o17) =>
    SystemHash.hash17(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, o7.hashCode, o8.hashCode, o9.hashCode, o10.hashCode, o11.hashCode, o12.hashCode, o13.hashCode, o14.hashCode, o15.hashCode, o16.hashCode, o17.hashCode, _hashSeed);
int _hash18(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6, Object? o7, Object? o8, Object? o9, Object? o10, Object? o11, Object? o12, Object? o13, Object? o14, Object? o15, Object? o16, Object? o17, Object? o18) =>
    SystemHash.hash18(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, o7.hashCode, o8.hashCode, o9.hashCode, o10.hashCode, o11.hashCode, o12.hashCode, o13.hashCode, o14.hashCode, o15.hashCode, o16.hashCode, o17.hashCode, o18.hashCode, _hashSeed);
int _hash19(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6, Object? o7, Object? o8, Object? o9, Object? o10, Object? o11, Object? o12, Object? o13, Object? o14, Object? o15, Object? o16, Object? o17, Object? o18, Object? o19) =>
    SystemHash.hash19(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, o7.hashCode, o8.hashCode, o9.hashCode, o10.hashCode, o11.hashCode, o12.hashCode, o13.hashCode, o14.hashCode, o15.hashCode, o16.hashCode, o17.hashCode, o18.hashCode, o19.hashCode, _hashSeed);
int _hash20(Object? o1, Object? o2, Object? o3, Object? o4, Object? o5, Object? o6, Object? o7, Object? o8, Object? o9, Object? o10, Object? o11, Object? o12, Object? o13, Object? o14, Object? o15, Object? o16, Object? o17, Object? o18, Object? o19, Object? o20) =>
    SystemHash.hash20(o1.hashCode, o2.hashCode, o3.hashCode, o4.hashCode, o5.hashCode, o6.hashCode, o7.hashCode, o8.hashCode, o9.hashCode, o10.hashCode, o11.hashCode, o12.hashCode, o13.hashCode, o14.hashCode, o15.hashCode, o16.hashCode, o17.hashCode, o18.hashCode, o19.hashCode, o20.hashCode, _hashSeed);
"##,
    ),
    // `o.call(x)` with a dynamic `o` that is a JavaScript object (not a
    // function): the CFE turns it into `o(x)`, which throws a
    // `NoSuchMethodError` for such an object in dart2js and DDC, instead of
    // calling its property `call`. A Dart object keeps its member `call`
    // (`corpus/js/655`). Only a dynamic call named `call` pays for the test.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "  if (JS('!', 'typeof # == \"function\" && # == \"call\"', obj, name)) {\n    return dgcall(obj, typeArgs, args, named);",
        "  if (JS<bool>('!', '# == \"call\"', name) &&\n      (JS<bool>('!', 'typeof # == \"function\"', obj) || isJsInterop(obj))) {\n    return dgcall(obj, typeArgs, args, named);",
    ),
    // `-O3`/`-O4` (`dart2js`'s `--omit-implicit-checks`): a dynamic call
    // checks the arity and the names of its arguments (`NoSuchMethodError`)
    // but not their types, nor the type arguments against the bounds, and a
    // dynamic `x.f = v` does not check `v` against the setter's type: the
    // parameter checks of `dart2js` that the level trusts.
    // `JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')` is the level
    // (`emit_js::own_sdk`, `dartforge_world::Constants`).
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "  // Now that we know the signature matches, we can perform type checks.\n  for (var i = 0; i < requiredCount; ++i) {",
        "  // Now that we know the signature matches, we can perform type checks.\n  if (JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')) return null;\n  for (var i = 0; i < requiredCount; ++i) {",
    ),
    // A list of another window has its class only after something looks for it
    // (`Ctx::adoption`), and here nothing does.
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "  if (JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')) return null;\n",
        r##"  if (JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')) {
    if (JS_GET_FLAG('HOST_VALUES')) {
      for (var i = 0; i < actualsCount; ++i) {
        adoptValue(JS('', '#[#]', actuals, i));
      }
      if (names != null) {
        for (var name in names) {
          adoptValue(JS('', '#[#]', namedActuals, name));
        }
      }
    }
    return null;
  }
  // The arguments may be those that JavaScript gives to a function of the program
  // (`Ctx::admits_any_object`), and the check of an `Object?` finds no class.
  if (JS_GET_FLAG('HOST_VALUES')) {
    for (var i = 0; i < actualsCount; ++i) {
      adoptHost(JS('', '#[#]', actuals, i));
    }
  }
"##,
    ),
    // What the program gets from JavaScript has its class from there on
    // (`Ctx::admits_any_object`): a dynamic read and a dynamic call.
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "    if (isJsInterop(obj) && _foreignMember(f, 1, 0)) return JS('', '#[#]', obj, f);\n",
        r##"    if (isJsInterop(obj) && _foreignMember(f, 1, 0)) {
      return JS_GET_FLAG('HOST_VALUES')
          ? adoptHost(JS('', '#[#]', obj, f))
          : JS('', '#[#]', obj, f);
    }
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"    if (JS<bool>('!', '# === void 0', obj)) return JS('', '#(...#)', f, args);
    if (JS_GET_FLAG('JAVASCRIPT_FUNCTIONS') &&
        JS<bool>('!', '(# instanceof # || Array.isArray(#))', obj, JS_CLASS_REF(Object), obj)) {
      return JS('', '#(...#)', f, args);
    }
    return JS('', '#.apply(#, #)', f, obj, args);
"##,
        r##"    final result = JS<bool>('!', '# === void 0', obj) ||
            JS_GET_FLAG('JAVASCRIPT_FUNCTIONS') &&
                JS<bool>('!', '(# instanceof # || Array.isArray(#))', obj,
                    JS_CLASS_REF(Object), obj)
        ? JS('', '#(...#)', f, args)
        : JS('', '#.apply(#, #)', f, obj, args);
    return JS_GET_FLAG('HOST_VALUES') ? adoptHost(result) : result;
"##,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "      for (var i = 0; i < typeParameterCount; i++) {",
        "      if (!JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')) for (var i = 0; i < typeParameterCount; i++) {",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "    if (setterType != null) {\n      return JS('', '#[#] = #.#(#)', obj, f, setterType,",
        "    if (setterType != null) {\n      if (JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')) {\n        return JS('', '#[#] = #', obj, f, value);\n      }\n      return JS('', '#[#] = #.#(#)', obj, f, setterType,",
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "      if (JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')) {\n        return JS('', '#[#] = #', obj, f, value);\n",
        "      if (JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')) {\n        if (JS_GET_FLAG('HOST_VALUES')) adoptValue(value);\n        return JS('', '#[#] = #', obj, f, value);\n",
    ),
    // A dynamic call names a program library's private member by its
    // production property (`_other$1c`, the library tag after the name,
    // `crate::production_private_name`): the `Symbol` of the
    // `NoSuchMethodError` and of `Invocation.memberName` shows the Dart
    // name, as on the VM.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "      if ($name[0] === '_') {\n        // Inverse of\n",
        "      if ($name[0] === '_') {\n        // A program library's private name in production: `_name` and\n        // the library tag (`\\$` and `[0-9a-z]`). Indexing only: a method\n        // called in a template is a live selector for the closed world.\n        let end = $name.length;\n        while (end > 2 && ($name[end - 1] >= '0' && $name[end - 1] <= '9' ||\n            $name[end - 1] >= 'a' && $name[end - 1] <= 'z')) end--;\n        if (end > 2 && end < $name.length && $name[end - 1] === '\\$') {\n          return $name.substring(0, end - 1);\n        }\n        // Inverse of\n",
    ),
    // The production profile shortens the keys of named parameters
    // (`emit_js_production`'s `named_args`), and a function type's recipe
    // carries the key (sorted by key): when a function type the program may
    // print cites a shortened key, `JS_GET_FLAG('NAMED_SOURCE_NAMES')` is
    // true and the printer shows the source names, in their order, through
    // the bootstrap's table of those keys (`dart.namedSourceName`).
    (
        None,
        "_internal/js_shared/lib/rti.dart",
        "              _Utils.asRti(_Utils.arrayAt(named, i + 2)), genericContext) +\n          ' ' +\n          _Utils.asString(_Utils.arrayAt(named, i));\n",
        "              _Utils.asRti(_Utils.arrayAt(named, i + 2)), genericContext) +\n          ' ' +\n          (JS_GET_FLAG('NAMED_SOURCE_NAMES')\n              ? _namedParameterName(_Utils.asString(_Utils.arrayAt(named, i)))\n              : _Utils.asString(_Utils.arrayAt(named, i)));\n",
    ),
    (
        None,
        "_internal/js_shared/lib/rti.dart",
        "    for (int i = 0; i < namedLength; i += 3) {\n      argumentsText += sep;\n",
        "    for (int k = 0; k < namedLength; k += 3) {\n      int i = JS_GET_FLAG('NAMED_SOURCE_NAMES') ? _namedParameterAt(named, k) : k;\n      argumentsText += sep;\n",
    ),
    (
        None,
        "_internal/js_shared/lib/rti.dart",
        "String _functionRtiToString(Rti functionType, List<String>? genericContext,\n",
        "/// The source name of a named parameter whose key the production profile\n/// shortened (`dart.namedSourceName`).\nString _namedParameterName(String key) =>\n    JS('String', 'dart.namedSourceName(#)', key);\n\n/// The position (`0, 3, 6…`) in `named` (triples of key, `required` and\n/// type, sorted by key) of the `k ~/ 3`-th named parameter in the order of\n/// the source names, the order the VM prints (an insertion sort: a method\n/// called in a template is a live selector for the closed world).\nint _namedParameterAt(Object named, int k) => JS('int', '''(() => {\n  let order = [], n = 0;\n  for (let i = 0; i < $named.length; i += 3) {\n    let x = dart.namedSourceName($named[i]), j = n++;\n    while (j > 0 && dart.namedSourceName($named[order[j - 1]]) > x) {\n      order[j] = order[j - 1];\n      j--;\n    }\n    order[j] = i;\n  }\n  return order[$k / 3];\n})()''');\n\nString _functionRtiToString(Rti functionType, List<String>? genericContext,\n",
    ),
    // `IdentityMap` (every map with `String`, `int` or other primitive keys,
    // and the `identity` maps) keeps its entries in cells linked in
    // insertion order and finds them through an object per kind of key, as
    // dart2js does, instead of a JavaScript `Map`: an integer key is an
    // element lookup (`docs/JS-PRODUCAO-VELOCIDADE.md` §10). The other keys
    // stay in a `Map`. Iteration checks the modification count before each
    // step, as before; `-0.0` keeps the key first inserted, a `NaN` key is
    // never found again and `addAll` counts only new keys, as on the VM.
    (
        Some("DARTFORGE_JSPROD_IDENTITY_MAP_CELLS"),
        "_internal/js_dev_runtime/private/identity_hash_map.dart",
        r##"base class IdentityMap<K, V> extends InternalMap<K, V> {
  final _map = JS('', 'new Map()');

  // We track the number of modifications done to the key set of the
  // hash map to be able to throw when the map is modified while being
  // iterated over.
  //
  // Value cycles after 2^30 modifications so that modification counts are
  // always unboxed (Smi) values. Modification detection will be missed if you
  // make exactly some multiple of 2^30 modifications between advances of an
  // iterator.
  @notNull
  int _modifications = 0;

  IdentityMap();
  IdentityMap.from(JSArray entries) {
    var map = _map;
    for (int i = 0, n = JS<int>('!', '#.length', entries); i < n; i += 2) {
      JS('', '#.set(#[#], #[#])', map, entries, i, entries, i + 1);
    }
  }

  int get length => JS<int>('!', '#.size', _map);
  bool get isEmpty => JS<bool>('!', '#.size == 0', _map);
  bool get isNotEmpty => JS<bool>('!', '#.size != 0', _map);

  Iterable<K> get keys => _JSMapIterable<K>(this, true);
  Iterable<V> get values => _JSMapIterable<V>(this, false);

  bool containsKey(Object? key) {
    return JS<bool>('!', '#.has(#)', _map, key);
  }

  bool containsValue(Object? value) {
    for (var v in JS('', '#.values()', _map)) {
      if (v == value) return true;
    }
    return false;
  }

  void addAll(Map<K, V> other) {
    if (other.isNotEmpty) {
      var map = _map;
      other.forEach((key, value) {
        JS('', '#.set(#, #)', map, key, value);
      });
      _modifications = (_modifications + 1) & 0x3fffffff;
    }
  }

  V? operator [](Object? key) {
    V value = JS('', '#.get(#)', _map, key);
    // coerce undefined to null.
    return JS<bool>('!', '# === void 0', value) ? null : value;
  }

  void operator []=(K key, V value) {
    var map = _map;
    int length = JS('!', '#.size', map);
    JS('', '#.set(#, #)', map, key, value);
    if (length != JS<int>('!', '#.size', map)) {
      _modifications = (_modifications + 1) & 0x3fffffff;
    }
  }

  V putIfAbsent(K key, V ifAbsent()) {
    if (JS<bool>('!', '#.has(#)', _map, key)) {
      return JS('', '#.get(#)', _map, key);
    }
    V value = ifAbsent();
    if (value == null) JS('', '# = null', value);
    JS('', '#.set(#, #)', _map, key, value);
    _modifications = (_modifications + 1) & 0x3fffffff;
    return value;
  }

  V? remove(Object? key) {
    V value = JS('', '#.get(#)', _map, key);
    if (JS<bool>('!', '#.delete(#)', _map, key)) {
      _modifications = (_modifications + 1) & 0x3fffffff;
    }
    // coerce undefined to null.
    return JS<bool>('!', '# === void 0', value) ? null : value;
  }

  void clear() {
    if (JS<int>('!', '#.size', _map) > 0) {
      JS('', '#.clear()', _map);
      _modifications = (_modifications + 1) & 0x3fffffff;
    }
  }
}

"##,
        r##"base class IdentityMap<K, V> extends InternalMap<K, V> {
  // The entries are cells `{k, v, n, p}` (key, value, next, previous) in a
  // list in insertion order, found by key through three tables, as in the
  // `JsLinkedHashMap` of dart2js: `String` keys in `_strings` and the
  // integers `k` with `(k & 0x3fffffff) === k` in `_nums`, objects without
  // prototype; every other key in the JavaScript `Map` `_rest`. As on the
  // VM, `-0.0` and `0` are one key (the cell keeps the first one) and a
  // `NaN` key is never found again: its cell is in no table. The cell of the
  // key `null` is in `_rest` under `undefined` too: a hole of a list, a group
  // that did not match or a function without a `return` is a `null` that is
  // `undefined` in JavaScript, and a lookup pays no test for it.
  Object? _strings;
  Object? _nums;
  Object? _rest;
  Object? _first;
  Object? _last;
  @notNull
  int _length = 0;

  // Value cycles after 2^30 modifications so that modification counts are
  // always unboxed (Smi) values. A field of its own: `_modifications`
  // overrides an abstract getter, which makes it an accessor pair.
  @notNull
  int _mods = 0;

  IdentityMap();
  IdentityMap.from(JSArray entries) {
    for (int i = 0, n = JS<int>('!', '#.length', entries); i < n; i += 2) {
      _put(JS('', '#[#]', entries, i), JS('', '#[#]', entries, i + 1));
    }
  }

  int get _modifications => _mods;

  /// What `_JSMapIterable` reads: `keys()` and `values()` return JavaScript
  /// iterators over the cells from the current first one.
  get _map => JS('', '''((c) => {
    let it = (keys) => ({next() {
      if (c == null) return {value: void 0, done: true};
      let x = c;
      c = c.n;
      return {value: keys ? x.k : x.v, done: false};
    }});
    return {keys: () => it(true), values: () => it(false)};
  })(#)''', _first);

  int get length => _length;
  bool get isEmpty => _length == 0;
  bool get isNotEmpty => _length != 0;

  Iterable<K> get keys => _JSMapIterable<K>(this, true);
  Iterable<V> get values => _JSMapIterable<V>(this, false);

  /// The cell of [key], or `null`/`undefined`.
  Object? _cell(Object? key) {
    if (JS<bool>('!', 'typeof # == "string"', key)) {
      var t = _strings;
      return t == null ? null : JS('', '#[#]', t, key);
    }
    if (JS<bool>('!', 'typeof # == "number" && (# & 0x3fffffff) === #', key,
        key, key)) {
      var t = _nums;
      return t == null ? null : JS('', '#[#]', t, key);
    }
    var t = _rest;
    return t == null ? null : JS('', '#.get(#)', t, key);
  }

  void _put(Object? key, Object? value) {
    if (value == null) JS('', '# = null', value);
    if (JS<bool>('!', 'typeof # == "string"', key)) {
      _putIn(_strings ??= JS<Object>('!', 'Object.create(null)'), key, value);
    } else if (JS<bool>(
        '!', 'typeof # == "number" && (# & 0x3fffffff) === #', key, key, key)) {
      _putIn(_nums ??= JS<Object>('!', 'Object.create(null)'), key, value);
    } else {
      var t = _rest ??= JS('', 'new Map()');
      var c = JS('', '#.get(#)', t, key);
      if (c != null) {
        JS('', '#.v = #', c, value);
      } else if (key == null) {
        c = _link(null, value);
        JS('', '#.set(null, #)', t, c);
        JS('', '#.set(void 0, #)', t, c);
      } else {
        c = _link(key, value);
        // A `NaN` key stays out of the table.
        if (JS<bool>('!', '# === #', key, key)) JS('', '#.set(#, #)', t, key, c);
      }
    }
  }

  void _putIn(Object table, Object? key, Object? value) {
    var c = JS('', '#[#]', table, key);
    if (c != null) {
      JS('', '#.v = #', c, value);
    } else {
      JS('', '#[#] = #', table, key, _link(key, value));
    }
  }

  /// A new cell at the end of the list.
  Object _link(Object? key, Object? value) {
    var last = _last;
    var c = JS<Object>('!', '{k: #, v: #, n: null, p: #}', key, value, last);
    if (last == null) {
      _first = c;
    } else {
      JS('', '#.n = #', last, c);
    }
    _last = c;
    _length++;
    _mods = (_mods + 1) & 0x3fffffff;
    return c;
  }

  bool containsKey(Object? key) => _cell(key) != null;

  bool containsValue(Object? value) {
    for (var c = _first; c != null; c = JS('', '#.n', c)) {
      if (JS('', '#.v', c) == value) return true;
    }
    return false;
  }

  void addAll(Map<K, V> other) {
    other.forEach((K key, V value) {
      _put(key, value);
    });
  }

  V? operator [](Object? key) {
    var c = _cell(key);
    return c == null ? null : JS('', '#.v', c);
  }

  void operator []=(K key, V value) {
    _put(key, value);
  }

  V putIfAbsent(K key, V ifAbsent()) {
    var c = _cell(key);
    if (c != null) return JS('', '#.v', c);
    V value = ifAbsent();
    if (value == null) JS('', '# = null', value);
    // `ifAbsent` may have added the key: `[]=`, as on the VM.
    _put(key, value);
    return value;
  }

  V? remove(Object? key) {
    var c = _cell(key);
    if (c == null) return null;
    if (JS<bool>('!', 'typeof # == "string"', key)) {
      JS('', 'delete #[#]', _strings, key);
    } else if (JS<bool>(
        '!', 'typeof # == "number" && (# & 0x3fffffff) === #', key, key, key)) {
      JS('', 'delete #[#]', _nums, key);
    } else {
      JS('', '#.delete(#)', _rest, key);
      if (key == null) {
        JS('', '#.delete(null)', _rest);
        JS('', '#.delete(void 0)', _rest);
      }
    }
    var p = JS('', '#.p', c);
    var n = JS('', '#.n', c);
    if (p == null) {
      _first = n;
    } else {
      JS('', '#.n = #', p, n);
    }
    if (n == null) {
      _last = p;
    } else {
      JS('', '#.p = #', n, p);
    }
    _length--;
    _mods = (_mods + 1) & 0x3fffffff;
    return JS('', '#.v', c);
  }

  void clear() {
    if (_length > 0) {
      _strings = _nums = _rest = _first = _last = null;
      _length = 0;
      _mods = (_mods + 1) & 0x3fffffff;
    }
  }

  void forEach(void action(K key, V value)) {
    int modifications = _mods;
    for (var c = _first; c != null; c = JS('', '#.n', c)) {
      action(JS('', '#.k', c), JS('', '#.v', c));
      if (modifications != _mods) {
        throw ConcurrentModificationError(this);
      }
    }
  }
}

"##,
    ),
    // The `Future` paths behind every `await` (`docs/JS-PRODUCAO-VELOCIDADE.md`
    // §11). A listener of a root-zone future, run in the root zone, calls
    // its callback as `_RootZone.runUnary` does, without evaluating the two
    // type arguments `runUnary` ignores there.
    (
        Some("DARTFORGE_JSPROD_FUTURE_PATHS"),
        "async/future_impl.dart",
        "  FutureOr<T> handleValue(S sourceResult) {\n    return _zone.runUnary<FutureOr<T>, S>(_onValue, sourceResult);\n  }\n",
        "  FutureOr<T> handleValue(S sourceResult) {\n    var zone = _zone;\n    if (identical(zone, _rootZone) && identical(Zone._current, _rootZone)) {\n      return _onValue(sourceResult);\n    }\n    return zone.runUnary<FutureOr<T>, S>(_onValue, sourceResult);\n  }\n",
    ),
    // Completing with a value that is not a `Future` at all (the common
    // case) is decided by the plain `is Future`, without evaluating
    // `Future<T>` in the future's environment: a value that is not a
    // `Future` is not a `Future<T>`.
    (
        Some("DARTFORGE_JSPROD_FUTURE_PATHS"),
        "async/future_impl.dart",
        "    if (value is Future<T>) {\n      _chainFuture(value);\n      return;\n    }\n    _asyncCompleteWithValue(value);\n",
        "    if (value is Future && value is Future<T>) {\n      _chainFuture(value);\n      return;\n    }\n    _asyncCompleteWithValue(unsafeCast<T>(value));\n",
    ),
    (
        Some("DARTFORGE_JSPROD_FUTURE_PATHS"),
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "    } else if (value is Future<T>) {\n      assert(!_future._isComplete);\n      _future._chainFuture(value);\n    } else {\n      _future._completeWithValue(value);\n    }\n",
        "    } else if (value is Future && value is Future<T>) {\n      assert(!_future._isComplete);\n      _future._chainFuture(value);\n    } else {\n      _future._completeWithValue(unsafeCast<T>(value));\n    }\n",
    ),
    // The JavaScript error of an exception that has a trace of its own: DDC
    // writes the trace in `message`. As in dart2js, the message is the text of
    // the exception and `stack` is the trace, from where the error leaves Dart.
    (
        Some("DARTFORGE_JSPROD_TRACE_IN_STACK"),
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        r#"      get message() {
        return super.message + "\\n    " + #(this[#]) + "\\n";
      }
"#,
        r#"      traceText() {
        return #(this[#]);
      }
"#,
    ),
    (
        Some("DARTFORGE_JSPROD_TRACE_IN_STACK"),
        "_internal/js_dev_runtime/patch/core_patch.dart",
        r#"    JS("", "throw #", dart.createErrorWithStack(error, stackTrace));
"#,
        r#"    final Object? thrown = dart.createErrorWithStack(error, stackTrace);
    JS('', '#["traceText"] && (#["stack"] = #["traceText"]())', thrown, thrown, thrown);
    JS("", "throw #", thrown);
"#,
    ),
    // The turn of the microtasks of Dart: a promise catches the error that the
    // program does not, and the page gets `unhandledrejection`. Here the error
    // goes to `window.onerror` before the next turn, as in dart2js. Of a page,
    // `reportError` does it, because the turn of a promise costs a tenth of the
    // one of `queueMicrotask` in Chrome; Node only has the latter. The choice
    // and the function of the turn are made once, as the callback is always
    // `_startMicrotaskLoop`. When the page takes `reportError` away later, the
    // next turn is already in the queue: it lets the error go first.
    (
        Some("DARTFORGE_JSPROD_QUEUE_MICROTASK"),
        "_internal/js_dev_runtime/patch/async_patch.dart",
        r#"    return _scheduleImmediateWithPromise;
"#,
        r#"    return unsafeCast(JS('', '''((host, loop) => {
      if (!host.reportError && host.queueMicrotask) {
        return () => { host.queueMicrotask(loop); };
      }
      const resolved = host.Promise.resolve(null);
      let turn = loop;
      const run = () => {
        try {
          turn();
        } catch (e) {
          if (host.reportError) {
            host.reportError(e);
          } else if (host.queueMicrotask) {
            turn = () => { turn = loop; resolved.then(run); };
            host.queueMicrotask(() => { turn = loop; throw e; });
          } else {
            host.setTimeout(() => { throw e; });
          }
        }
      };
      return () => { resolved.then(run); };
    })(#, #)''', dart.global_, _startMicrotaskLoop));
"#,
    ),
    // JS351. After an end of the stack in asynchronous code, the next tasks of the
    // program run. `patch_dart_sdk` has the same for the development profile.
    (
        None,
        "async/schedule_microtask.dart",
        r#"    _nextCallback = _lastCallback = newEntry;
    if (!_isInCallbackLoop) {
      _AsyncRun._scheduleImmediate(_startMicrotaskLoop);
    }
"#,
        r#"    if (!_isInCallbackLoop) {
      _AsyncRun._scheduleImmediate(_startMicrotaskLoop);
    }
    _nextCallback = _lastCallback = newEntry;
"#,
    ),
    // The loop is one function value, not one for each turn.
    (
        Some("DARTFORGE_JSPROD_QUEUE_MICROTASK"),
        "async/schedule_microtask.dart",
        r#"void _startMicrotaskLoop() {
"#,
        r#"void Function()? _loop;

void _startMicrotaskLoop() {
"#,
    ),
    (
        Some("DARTFORGE_JSPROD_QUEUE_MICROTASK"),
        "async/schedule_microtask.dart",
        r#"    if (_nextCallback != null) {
      _AsyncRun._scheduleImmediate(_startMicrotaskLoop);
"#,
        r#"    if (_nextCallback != null) {
      _AsyncRun._scheduleImmediate(_loop ??= _startMicrotaskLoop);
"#,
    ),
    (
        Some("DARTFORGE_JSPROD_QUEUE_MICROTASK"),
        "async/schedule_microtask.dart",
        r#"    if (!_isInCallbackLoop) {
      _AsyncRun._scheduleImmediate(_startMicrotaskLoop);
"#,
        r#"    if (!_isInCallbackLoop) {
      _AsyncRun._scheduleImmediate(_loop ??= _startMicrotaskLoop);
"#,
    ),
    // The two callbacks of an `await` depend only on the body of the
    // `async` invocation: they are made on its first `await` and kept on the
    // body function, instead of two closures (with their rti) per `await`
    // (`docs/JS-PRODUCAO-VELOCIDADE.md` §12). Nothing observes their
    // identity; each `await` registers them on its own listener.
    (
        Some("DARTFORGE_JSPROD_AWAIT_CALLBACKS"),
        "_internal/js_dev_runtime/patch/async_patch.dart",
        r#"void _awaitOnObject(Object? object, _WrappedAsyncBody bodyFunction) {
  FutureOr<dynamic> Function(dynamic) thenCallback =
      (result) => bodyFunction(async_status_codes.SUCCESS, result);

  Function errorCallback = (dynamic error, StackTrace stackTrace) {
    final wrappedException = dart.createErrorWithStack(error, stackTrace);
    bodyFunction(async_status_codes.ERROR, wrappedException);
  };
"#,
        r#"void _awaitOnObject(Object? object, _WrappedAsyncBody bodyFunction) {
  FutureOr<dynamic> Function(dynamic)? thenCallback =
      unsafeCast(JS('', '#.\$awaitThen', bodyFunction));
  Function? errorCallback = unsafeCast(JS('', '#.\$awaitError', bodyFunction));
  if (thenCallback == null || errorCallback == null) {
    thenCallback =
        (result) => bodyFunction(async_status_codes.SUCCESS, result);
    errorCallback = (dynamic error, StackTrace stackTrace) {
      final wrappedException = dart.createErrorWithStack(error, stackTrace);
      bodyFunction(async_status_codes.ERROR, wrappedException);
    };
    JS('', '#.\$awaitThen = #', bodyFunction, thenCallback);
    JS('', '#.\$awaitError = #', bodyFunction, errorCallback);
  }
"#,
    ),
    // The error that an `await` receives goes to the body of the `async`
    // function, whose `catch` reads the Dart object and its trace, and which
    // completes a future with both when it does not catch it: the page never
    // sees the JavaScript error around them. DDC makes a `RethrownDartError`,
    // and `super()` captures a stack that nobody reads, for each `async`
    // function that the error crosses: 3.4 us of the 3.6 us of such an `await`
    // in Node. An object with the same prototype and the same two properties
    // takes its place, as the `ExceptionAndStackTrace` of dart2js does, and the
    // Dart object is linked to it, as before, for `Error.stackTrace`: an object
    // of JavaScript may refuse that.
    (
        Some("DARTFORGE_JSPROD_AWAITED_ERRORS"),
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        r#"// This is a utility function: it is only intended to be called from dev
// tools.
"#,
        r#"/// A [RethrownDartError] that captures no stack of JavaScript: it may not
/// reach the page.
final Object _ErrorWithoutStack = JS('!', '''((base) => {
  function ErrorWithoutStack(error, trace) {
    this[#] = error;
    this[#] = trace;
    if (typeof error == "object" && error[#] == null) {
      try { error[#] = this; } catch (_) {}
    }
  }
  ErrorWithoutStack.prototype = base.prototype;
  return ErrorWithoutStack;
})(#)''', _thrownValue, _stackTrace, _jsError, _jsError, RethrownDartError);

/// [createErrorWithStack] for the body of an `async` function, which gives the
/// page nothing of what it catches.
Object? awaitedError(Object exception, StackTrace trace) {
  if (JS<bool>('!', '# instanceof #', trace, JS_CLASS_REF(_StackTrace))) {
    var originalError = JS<_StackTrace>('!', '#', trace)._jsError;
    if (identical(exception, getThrown(originalError))) {
      return originalError;
    }
  }
  return JS('', 'new #(#, #)', _ErrorWithoutStack, exception, trace);
}

// This is a utility function: it is only intended to be called from dev
// tools.
"#,
    ),
    // The link of an `Error` of Dart that a future receives: only
    // `Error.stackTrace` reads it.
    (
        Some("DARTFORGE_JSPROD_AWAITED_ERRORS"),
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        "    JS('', 'new #(#, #)', RethrownDartError, error, stackTrace);
",
        "    JS('', 'new #(#, #)', _ErrorWithoutStack, error, stackTrace);
",
    ),
    // The callback of an `await` takes the error and the trace, and nobody reads
    // what it returns: no test of its type, and no check of its result.
    (
        Some("DARTFORGE_JSPROD_AWAITED_ERRORS"),
        "async/future_impl.dart",
        "    assert(handlesError && hasErrorCallback);
    var errorCallback = this.errorCallback; // To enable promotion.
",
        r#"    assert(handlesError && hasErrorCallback);
    if ((state & maskAwait) != 0 &&
        identical(_zone, _rootZone) &&
        identical(Zone._current, _rootZone)) {
      return unsafeCast(
          unsafeCast<dynamic Function(Object, StackTrace)>(this.errorCallback)(
              asyncError.error, asyncError.stackTrace));
    }
    var errorCallback = this.errorCallback; // To enable promotion.
"#,
    ),
    (
        Some("DARTFORGE_JSPROD_AWAITED_ERRORS"),
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "final wrappedException = dart.createErrorWithStack(error, stackTrace);",
        "final wrappedException = dart.awaitedError(error, stackTrace);",
    ),
    // Every `await` on a `_Future` called `_thenAwait<dynamic>`, which
    // evaluates `_Future<E>` from `E` and `_FutureListener<T, E>` from the
    // future's own type and `E` (a `bind` and two `_eval`s, a `Map` lookup
    // each: ~11% of `async_await`, `docs/JS-PRODUCAO-VELOCIDADE.md` §14).
    // `await` now makes a `_Future<dynamic>` and, in the root zone, a
    // `_FutureListener<dynamic, dynamic>`: closed types, evaluated once. The
    // listener's types are not observed there (the callback is a
    // `Function`, `S` only types the value that `T` already guarantees, and
    // only another zone's `runUnary` handler would see them).
    (
        Some("DARTFORGE_JSPROD_AWAIT_LISTENERS"),
        "async/future_impl.dart",
        "  void _ignore() {\n",
        "  /// `_thenAwait<dynamic>` for `await` (production): in the root zone the\n  /// listener's types are closed.\n  Future<dynamic> _thenAwaitDynamic(\n      FutureOr<dynamic> f(dynamic value), Function onError) {\n    _Future<dynamic> result = new _Future<dynamic>();\n    _addListener(identical(Zone._current, _rootZone)\n        ? new _FutureListener<dynamic, dynamic>.thenAwait(result, f, onError)\n        : new _FutureListener<T, dynamic>.thenAwait(result, f, onError));\n    return result;\n  }\n\n  void _ignore() {\n",
    ),
    (
        Some("DARTFORGE_JSPROD_AWAIT_LISTENERS"),
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "    object._thenAwait(thenCallback, errorCallback);\n",
        "    object._thenAwaitDynamic(thenCallback, errorCallback);\n",
    ),
    (
        Some("DARTFORGE_JSPROD_AWAIT_LISTENERS"),
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "    future._thenAwait(thenCallback, errorCallback);\n",
        "    future._thenAwaitDynamic(thenCallback, errorCallback);\n",
    ),
    // JS116. The continuation of an `await` received by the `then` of a future
    // written by the user takes the type argument of that future, as on the VM
    // (`_SuspendState._awaitUserDefinedFuture`): `then` cannot cast it to
    // `Function(dynamic)` nor call it dynamically with a value of another
    // type. dart2js gives a `(dynamic) => void` and the ill-typed value goes on
    // (UP51). A library future already guarantees its value: its branch is
    // the same, and this one is a function of its own. It names the function of
    // `dart:_runtime`, which the emitter writes in place: the text of the one of
    // `dart:_internal` calls it, and nothing defines it. At `-O3` and `-O4`, which
    // drop the implicit checks, the value is not checked, as in dart2js.
    //
    // An error that `then` throws leaves the function through the `await`;
    // on the VM the function has already suspended, so from then on its future
    // completes at once and not in a microtask (`_SuspendState._handleException`):
    // the `await` takes the completer of the function, which the `async*` ones do
    // not have. When `then` has already run the function to its end, and only then
    // throws, its future has a result: the error goes to one that nobody listens
    // to, which hands it to the zone.
    (
        None,
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "    show JS, JS_RAW_EXCEPTION, JSExportName, RAW_DART_FUNCTION_REF;\n",
        "    show JS, JS_CLASS_REF, JS_GET_FLAG, JS_RAW_EXCEPTION, JSExportName, RAW_DART_FUNCTION_REF, TYPE_REF;\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "    object.then(thenCallback, onError: errorCallback);\n",
        "    _awaitUserFuture(object, thenCallback, errorCallback, completer);\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "{\n  _awaitOnObject(object, bodyFunction);\n",
        "{\n  _awaitOnObject(object, bodyFunction, completer);\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "}\n\n  _awaitOnObject(object, bodyFunction);\n",
        "}\n\n  _awaitOnObject(object, bodyFunction, null);\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "void _awaitOnObject(Object? object, _WrappedAsyncBody bodyFunction) {\n",
        "void _awaitOnObject(Object? object, _WrappedAsyncBody bodyFunction,\n    _AsyncAwaitCompleter? completer) {\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "  completer.completeError(dart.getThrown(object)!, dart.stackTrace(object));\n",
        "  if (completer.isCompleted) completer = _AsyncAwaitCompleter();\n  completer.completeError(dart.getThrown(object)!, dart.stackTrace(object));\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "typedef _WrappedAsyncBody = void Function(int errorCode, Object? result);\n",
        r#"typedef _WrappedAsyncBody = void Function(int errorCode, Object? result);

/// `await` on a future that is not a [_Future], in the function of [completer].
void _awaitUserFuture(Future object, Function next, Function onError,
    _AsyncAwaitCompleter? completer) {
  try {
    object.then(
        unsafeCast(JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')
            ? next
            : dart.fn(JS('', '(value) => #(value)', next),
                dart.extractTypeArguments<Future>(object, _continuationType))),
        onError: onError);
  } catch (_) {
    if (completer != null) completer.isSync = true;
    rethrow;
  }
}

/// The type of the function that continues an `await` on a `Future<T>`.
Object? _continuationType<T>() => TYPE_REF<dynamic Function(T)>();
"#,
    ),
    // In the root zone, `registerBinaryCallback` returns its callback: the
    // body of every `async` invocation was a `dart.fn` closure (with its
    // rti) around the protected step, made through `Zone.current`'s
    // getter. There the protected step itself is the body; another zone
    // still registers the callback.
    (
        Some("DARTFORGE_JSPROD_ROOT_ZONE_BODIES"),
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "  return Zone.current.registerBinaryCallback((int errorCode, dynamic result) {\n",
        "  if (identical(Zone._current, _rootZone)) return unsafeCast(protected);\n  return Zone.current.registerBinaryCallback((int errorCode, dynamic result) {\n",
    ),
    // JS345. An error of the delivery of the result (the end of the stack, a zone
    // that throws) goes to the caller, and not to a `catch` of the
    // function: it has a mark. The step marks the errors of `_asyncRethrow` and
    // `_asyncStarHelper` (`async_machine::deliver`). The loop sets the mark before it
    // calls the step with an error, and the step takes it away: one that it cannot even
    // enter would be called for ever. `patch_dart_sdk` has the same for the development
    // profile.
    //
    // JS391. `complete` refuses a `null` that the function cannot give, which gets there
    // where nothing has checked the value: at `-O3` and `-O4`, and at every level from a
    // member of a class of `package:js`. That error is one of the `return`, without the
    // mark, and ends the function.
    (
        None,
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "  bool get isCompleted => !_future._mayComplete;\n",
        "  bool get isCompleted => !_future._mayComplete;\n\n  /// Whether the function can give `null`.\n  bool get _takesNull => null is T;\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "void _asyncReturn(Object? object, _AsyncAwaitCompleter completer) {\n  completer.complete(object);\n}\n",
        r#"void _asyncReturn(Object? object, _AsyncAwaitCompleter completer) {
  // A `catch` starts with a call, and there may be no stack for it.
  var delivered = false;
  try {
    completer.complete(object);
    delivered = true;
  } finally {
    if (!delivered) {
      _undelivered = true;
      if (object == null) _undelivered = completer._takesNull;
    }
  }
}

/// Whether the error on its way out of a step is one of the delivery of its result.
bool _undelivered = false;
"#,
    ),
    (
        None,
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "              } catch (error) {\n                result = error;\n",
        "              } catch (error) {\n                if (#) {\n                  # = false;\n                  throw error;\n                }\n                # = true;\n                result = error;\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "function,\n      async_status_codes.ERROR",
        "_undelivered,\n      _undelivered,\n      _undelivered,\n      function,\n      async_status_codes.ERROR",
    ),
    // JS297. A final static whose initializer reads it: the read runs the
    // initializer again, as on the VM and in dart2js (`lazyFinal` of
    // `fragment_emitter.dart`). A recursion that does not end is a
    // `StackOverflowError`; one that ends leaves the value of the inner run,
    // and the outer one, which would set the field a second time, throws. The
    // official runtime throws at the inner read (UP179); `patch_dart_sdk`
    // changes the one of the development profile. The error is the one of a
    // `late final` field, with the same text in both SDKs.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "    if (init == null) return value;\n    if (final && initialized) $throwLateInitializationError($name);\n",
        "    if (init == null) return value;\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "    // Must set before calling init in case it is recursive.\n    initialized = true;\n    try {\n      value = init();\n    } catch (e) {\n      // Reset to false so the initializer can be executed again if the\n      // exception was caught.\n      initialized = false;\n      throw e;\n    }\n",
        "    const result = init();\n    if (final && init == null) $throwLateInitializationError($name);\n    value = result;\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        "  throw internal.LateError(name);\n",
        "  throw internal.LateError.fieldADI(name);\n",
    ),
    // The iterator of a `sync*`, as in dart2js. `current` is the value that the
    // body left: only `null` (before the first `moveNext`, after the last) is
    // checked, at the levels that check implicit casts.
    //
    // `moveNext` has one end for the two ways that a body finishes: V8 puts a step
    // in the loop of the program only while the functions around it are small, and
    // this one took 404 of the 920 bytes that they may have together. The error of
    // a nested iterator stays the JavaScript exception, which has the stack
    // (JS301).
    (
        None,
        "_internal/js_dev_runtime/patch/async_patch.dart",
        r#"  bool moveNext() {
    Object? errorValue;
    int errorCode = async_status_codes.SUCCESS;
    while (true) {
      final nestedIterator = _nestedIterator;
      if (nestedIterator != null) {
        try {
          if (nestedIterator.moveNext()) {
            _current = nestedIterator.current;
            return true;
          } else {
            _nestedIterator = null;
          }
        } catch (error) {
          errorValue = error;
          errorCode = async_status_codes.ERROR;
          _nestedIterator = null;
        }
      }

      var value = _resumeBody(errorCode, errorValue);

      if (async_status_codes.SYNC_STAR_YIELD == value) {
        // The state-machine has assgned the value to _current.
        return true;
      }
      if (async_status_codes.SYNC_STAR_DONE == value) {
        _current = null;
        var suspendedBodies = _suspendedBodies;
        if (suspendedBodies == null || suspendedBodies.isEmpty) {
          // Overwrite the body with a stub for an empty iterable. If [moveNext]
          // is called 'too many' times, it continues to return `false`.
          _body = RAW_DART_FUNCTION_REF(_terminatedBody);
          return false;
        }
        // Resume the innermost suspended iterator.
        _body = suspendedBodies.removeLast();
        errorCode = async_status_codes.SUCCESS;
        errorValue = null;
        continue;
      }
      if (async_status_codes.SYNC_STAR_YIELD_STAR == value) {
        // The call to _yieldStar has modified the state.
        errorCode = async_status_codes.SUCCESS;
        errorValue = null;
        continue;
      }
      if (async_status_codes.SYNC_STAR_UNCAUGHT_EXCEPTION == value) {
        errorValue = _datum;
        _datum = null;
        var suspendedBodies = _suspendedBodies;
        if (suspendedBodies == null || suspendedBodies.isEmpty) {
          _current = null;
          // Overwrite the body with a stub for an empty iterable. If [moveNext]
          // is called after the exception propagates out of the `yield*` stack,
          // it will return `false`.
          _body = RAW_DART_FUNCTION_REF(_terminatedBody);

          // This is a wrapped exception, so we use JavaScript throw to throw
          // it.
          JS('', 'throw #', errorValue);
          // The above is not seen as terminating, so we need this return:
          return false; // unreachable
        }
        // Resume the innermost suspended iterator.
        _body = suspendedBodies.removeLast();
        errorCode = async_status_codes.ERROR;
        continue;
      }
      throw StateError('sync*');
    }
  }

"#,
        r#"  bool moveNext() {
    Object? errorValue;
    int errorCode = async_status_codes.SUCCESS;
    while (true) {
      final nestedIterator = _nestedIterator;
      if (nestedIterator != null) {
        try {
          if (nestedIterator.moveNext()) {
            _current = nestedIterator.current;
            return true;
          }
          _nestedIterator = null;
        } catch (_) {
          errorValue = JS_RAW_EXCEPTION();
          errorCode = async_status_codes.ERROR;
          _nestedIterator = null;
        }
      }
      final value = _resumeBody(errorCode, errorValue);
      if (async_status_codes.SYNC_STAR_YIELD == value) return true;
      errorCode = async_status_codes.SUCCESS;
      errorValue = null;
      if (async_status_codes.SYNC_STAR_YIELD_STAR == value) continue;
      if (async_status_codes.SYNC_STAR_DONE == value) {
        _current = null;
      } else {
        errorCode = async_status_codes.ERROR;
        errorValue = _datum;
        _datum = null;
      }
      final suspendedBodies = _suspendedBodies;
      if (suspendedBodies == null || suspendedBodies.isEmpty) {
        _body = RAW_DART_FUNCTION_REF(_terminatedBody);
        if (errorCode == async_status_codes.SUCCESS) return false;
        _current = null;
        JS('', 'throw #', errorValue);
        return false; // unreachable
      }
      _body = suspendedBodies.removeLast();
    }
  }

"#,
    ),
    (
        None,
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "  T get current {\n    return _current as T;\n  }\n",
        "  T get current {\n\
\x20   final value = _current;\n\
\x20   if (value != null) return value;\n\
\x20   return value as dynamic; // implicit: as T\n\
\x20 }\n",
    ),
    // `yield*` of another `sync*` takes its body without an iterator around it. The
    // parameter is trusted: only the code of a `yield*` calls it, with an operand
    // already converted. The class of the iterable is private and has no subclass:
    // `instanceof` is its `is`.
    (
        None,
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "  int _yieldStar(Iterable<T> iterable) {\n\
\x20   if (iterable is _SyncStarIterable) {\n\
\x20     // Promotion fails, so we need this zero-cost 'cast'.\n\
\x20     _SyncStarIterable<T> syncStarIterable = JS('', '#', iterable);\n\
\x20     _SyncStarIterator inner = syncStarIterable.iterator;\n\
\x20     // Suspend the current state machine and start acting on behalf of\n\
\x20     // the nested state machine.\n\
\x20     //\n\
\x20     // TODO(sra): Recognize \"tail yield*\" statements and avoid\n\
\x20     // suspending the current body when all it will do is step without\n\
\x20     // effect to ITERATION_ENDED.\n\
\x20     (_suspendedBodies ??= []).add(_body);\n\
\x20     _body = inner._body;\n",
        "  @pragma('dart2js:parameter:trust')\n\
\x20 int _yieldStar(Iterable<T> iterable) {\n\
\x20   if (JS<bool>('!', '# instanceof #', iterable, JS_CLASS_REF(_SyncStarIterable))) {\n\
\x20     _SyncStarIterable<T> syncStarIterable = JS('', '#', iterable);\n\
\x20     final inner = JS('', '#()', syncStarIterable._outerHelper);\n\
\x20     JS('', '#.push(#)', _suspendedBodies ??= [], _body);\n\
\x20     _body = inner;\n",
    ),
    // A lazy static becomes a data property once initialized (or first
    // written), as the comment of `defineLazyField` intends: reading
    // `Zone._current` or `_rootZone` is a property load instead of a call
    // to the lazy getter. Writable even when final: Dart code never writes
    // a final static. Only on library objects: V8 turns a class (a
    // function) whose accessor is redefined into a dictionary, and every
    // static of that class gets slower (`json_encode`'s `Stopwatch`).
    (
        Some("DARTFORGE_JSPROD_LAZY_DATA_PROPERTIES"),
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "    init = null;\n    return value;\n  };\n",
        "    init = null;\n    if (typeof $to != 'function') $defineProperty($to, $name, {value, writable: true});\n    return value;\n  };\n",
    ),
    (
        Some("DARTFORGE_JSPROD_LAZY_DATA_PROPERTIES"),
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "      init = null;\n      value = x;\n      setter(x);\n",
        "      init = null;\n      value = x;\n      setter(x);\n      if (typeof $to != 'function') $defineProperty($to, $name, {value, writable: true});\n",
    ),
    // Each of those definitions changes the shape of the library object, and
    // V8 copies the whole shape: the first reads of `n` fields cost `n²`, one
    // second for a library with 1000. The object of a prototype has a shape of
    // its own that is changed in place, and `dart2js` makes one of the object
    // that holds its static fields (`convertToFastObject`,
    // `js_emitter/startup_emitter/fragment_emitter.dart`). Writing a field of
    // such an object is slower, so a small library stays as it is: up to 64
    // fields the copies cost less than a millisecond. The count is the one of
    // the object, which keeps it: each class has a definition of its own, and
    // so has each variable of a program with deferred imports.
    (
        Some("DARTFORGE_JSPROD_LAZY_DATA_PROPERTIES"),
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "  for (var name in getOwnNamesAndSymbols(from)) {\n    defineLazyField(to, name, getOwnPropertyDescriptor(from, name));\n  }\n}\n",
        r#"  var count = 0;
  for (var name in getOwnNamesAndSymbols(from)) {
    defineLazyField(to, name, getOwnPropertyDescriptor(from, name));
    count++;
  }
  if (JS<bool>('!', 'typeof # == "function"', to)) return;
  final key = JS('', 'Symbol.for("dartforge.lazies")');
  final before = JS<int>('!', '#[#] || 0', to, key);
  final after = before + count;
  JS('', '#[#] = #', to, key, after);
  if (before <= 64 && after > 64) JS('', 'Object.setPrototypeOf({}, #)', to);
}
"#,
    ),
    // `List.sort()` without a comparator ran the Dart `Sort.sort` with
    // `Comparable.compare(a as Comparable, b as Comparable)` at each
    // comparison. When every element is a JavaScript number (or every one a
    // string), the native `Array.prototype.sort` with the comparator of
    // `num.compareTo` (`-0.0` before `0.0`, `NaN` last) or of
    // `String.compareTo` (code units) sorts the same: two elements compare
    // as 0 only when they are the same value, so the sorted list is the only
    // one, stable sort or not, and the comparator has no effect to order.
    // Anything else (a `null`, a `bool`, objects, a list of one element)
    // goes to `Sort.sort` as before, with its errors.
    (
        Some("DARTFORGE_JSPROD_PRIMITIVE_SORT"),
        "_internal/js_dev_runtime/private/js_array.dart",
        "    if (compare == null) {\n      Sort.sort(\n          this, (a, b) => Comparable.compare(a as Comparable, b as Comparable));\n",
        r#"    if (compare == null) {
      if (JS<bool>('!', r'''((a) => {
        const n = a.length, kind = n > 1 ? typeof a[0] : "";
        if (kind !== "number" && kind !== "string") return false;
        for (let i = 1; i < n; i++) if (typeof a[i] !== kind) return false;
        a.sort(kind === "string" ? (x, y) => x < y ? -1 : x > y ? 1 : 0 :
          (x, y) => x < y ? -1 : x > y ? 1 : x === y ? (x !== 0 || (1 / x < 0) === (1 / y < 0) ? 0 : 1 / x < 0 ? -1 : 1) : x !== x ? (y !== y ? 0 : 1) : -1);
        return true;
      })(#)''', this)) {
        return;
      }
      Sort.sort(
          this, (a, b) => Comparable.compare(a as Comparable, b as Comparable));
"#,
    ),
    // `==` of a receiver whose static type says nothing (`E` in
    // `List.contains`/`indexOf`, `Map.containsValue`, `dynamic`): a
    // JavaScript number, string or boolean has the `==` of identity
    // (`Object.==`, which `JSNumber`, `JSString` and `JSBool` keep), so the
    // answer is `x === y` without reading `_equals` on the primitive's
    // prototype and calling it (`docs/JS-PRODUCAO-VELOCIDADE.md` §12).
    (
        Some("DARTFORGE_JSPROD_EQUALS_PRIMITIVES"),
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "  if (JS<bool>('!', '# == null', x)) return JS<bool>('!', '# == null', y);\n  var probe = JS('', '#[#]', x, extensionSymbol('_equals'));\n",
        "  if (JS<bool>('!', '# == null', x)) return JS<bool>('!', '# == null', y);\n  if (JS<bool>('!', 'typeof # == \"number\" || typeof # == \"string\" || typeof # == \"boolean\"', x, x, x)) {\n    return JS<bool>('!', '# === #', x, y);\n  }\n  var probe = JS('', '#[#]', x, extensionSymbol('_equals'));\n",
    ),
    // `List.filled` of a short list (the `writeMap` of every JSON object
    // allocates one) fills it with a JavaScript loop, and a long one with
    // `Array.prototype.fill` before the array's rti is set: `JSArray.of`
    // writes the rti as a symbol property, and V8's `fill` leaves its fast
    // path for an array whose map is no longer the initial one (by hand,
    // `json_encode/ascii_json` 40,9 → 32,4 µs/op with the rti after `fill`,
    // 33,7 with the loop; `docs/JS-PRODUCAO-VELOCIDADE.md` §12 and §13).
    (
        Some("DARTFORGE_JSPROD_SHORT_FILL"),
        "_internal/js_dev_runtime/patch/core_patch.dart",
        "    var list = JSArray<E>.of(JS('', 'new Array(#)', length));\n    JS('', '#.fill(#)', list, fill);\n",
        "    var array = JS<Object>('!', 'new Array(#)', length);\n    if (length < 64) {\n      for (var i = 0; i < length; i++) {\n        JS('', '#[#] = #', array, i, fill);\n      }\n    } else {\n      JS('', '#.fill(#)', array, fill);\n    }\n    var list = JSArray<E>.of(array);\n",
    ),
    // `JSArray.join` converted each element into a `List<String>.filled`
    // (the rti of `JSArray<String>` evaluated, and the immutability check of
    // each indexed set): the strings go to a JavaScript array of their own,
    // which never escapes, with the same reads and conversions.
    (
        Some("DARTFORGE_JSPROD_ARRAY_JOIN"),
        "_internal/js_dev_runtime/private/js_array.dart",
        "    var list = List<String>.filled(length, \"\");\n    for (int i = 0; i < length; i++) {\n      list[i] = \"${this[i]}\";\n    }\n",
        "    var list = JS('', 'new Array(#)', length);\n    for (int i = 0; i < length; i++) {\n      JS('', '#[#] = #', list, i, \"${this[i]}\");\n    }\n",
    ),
    // `IdentitySet` (every `Set<int>`/`Set<String>` and the `identity` sets)
    // keeps its elements in cells linked in insertion order, found through
    // an object for the small integers and a JavaScript `Map` for the rest,
    // instead of a JavaScript `Set`: an integer element is an element
    // lookup, as in the `LinkedHashSet` of dart2js (`docs/JS-PRODUCAO-VELOCIDADE.md` §12). Its
    // own iterator walks the cells and checks the modification count before
    // each step, as the `Set`-based one did. `-0.0` and `0.0` are the one
    // property `0` of `_nums`, and the cell keeps the zero added first, as on
    // the VM (JS164). A `NaN` equals no element, itself included, as in dart2js
    // (`identical` is `===`): its cell is in the list only, so each `add`
    // inserts one more and none is found again.
    (
        Some("DARTFORGE_JSPROD_IDENTITY_SET_CELLS"),
        "_internal/js_dev_runtime/private/identity_hash_set.dart",
        r##"base class IdentitySet<E> extends InternalSet<E> {
  /// The backing store for this set.
  @notNull
  final _map = JS('', 'new Set()');

  @notNull
  int _modifications = 0;

  IdentitySet();

  Set<E> _newSet() => IdentitySet<E>();

  Set<R> _newSimilarSet<R>() => IdentitySet<R>();

  bool contains(Object? element) {
    return JS<bool>('!', '#.has(#)', _map, element);
  }

  E? lookup(Object? element) {
    return element is E && JS<bool>('!', '#.has(#)', _map, element)
        ? element
        : null;
  }

  bool add(E element) {
    var map = _map;
    if (JS<bool>('!', '#.has(#)', map, element)) return false;
    JS('', '#.add(#)', map, element);
    _modifications = (_modifications + 1) & 0x3fffffff;
    return true;
  }

  void addAll(Iterable<E> objects) {
    var map = _map;
    int length = JS('', '#.size', map);
    for (E key in objects) {
      JS('', '#.add(#)', map, key);
    }
    if (length != JS<int>('!', '#.size', map)) {
      _modifications = (_modifications + 1) & 0x3fffffff;
    }
  }

  bool remove(Object? element) {
    if (JS<bool>('!', '#.delete(#)', _map, element)) {
      _modifications = (_modifications + 1) & 0x3fffffff;
      return true;
    }
    return false;
  }

  void clear() {
    var map = _map;
    if (JS<int>('!', '#.size', map) > 0) {
      JS('', '#.clear()', map);
      _modifications = (_modifications + 1) & 0x3fffffff;
    }
  }
}
"##,
        r##"base class IdentitySet<E> extends InternalSet<E> {
  // The elements are cells `{k, n, p}` (element, next, previous) in a list
  // in insertion order, found through two tables: the integers `k` with
  // `(k & 0x3fffffff) === k` in `_nums`, an object without prototype (the
  // lookup is an element read), and every other element in the JavaScript
  // `Map` `_rest`. `String` elements stay in the `Map`: a string built at
  // run time is hashed there once, while a property lookup internalizes it
  // (`<String>{}..add('k$i')` 1.7x slower in an object). The cell of `null`
  // is there under `undefined` too, as in [IdentityMap].
  Object? _nums;
  Object? _rest;
  Object? _first;
  Object? _last;
  @notNull
  int _length = 0;

  // Cycles after 2^30 modifications (a Smi). A field of its own:
  // `_modifications` overrides an abstract getter.
  @notNull
  int _mods = 0;

  IdentitySet();

  int get _modifications => _mods;

  /// What `InternalSet._jsIterator` reads: `values()` returns a JavaScript
  /// iterator over the cells from the current first one.
  get _map => JS('', '''((c) => ({values() {
    return {next() {
      if (c == null) return {value: void 0, done: true};
      let x = c;
      c = c.n;
      return {value: x.k, done: false};
    }};
  }}))(#)''', _first);

  Set<E> _newSet() => IdentitySet<E>();

  Set<R> _newSimilarSet<R>() => IdentitySet<R>();

  int get length => _length;
  bool get isEmpty => _length == 0;
  bool get isNotEmpty => _length != 0;

  Iterator<E> get iterator => _IdentitySetIterator<E>(this, _first);

  /// The cell of [element], or `null`/`undefined`.
  Object? _cell(Object? element) {
    if (JS<bool>('!', 'typeof # == "number" && (# & 0x3fffffff) === #',
        element, element, element)) {
      var t = _nums;
      return t == null ? null : JS('', '#[#]', t, element);
    }
    var t = _rest;
    return t == null ? null : JS('', '#.get(#)', t, element);
  }

  bool contains(Object? element) => _cell(element) != null;

  /// The element of the set equal to [element]: that of its cell, which for
  /// a zero is the zero added first.
  E? lookup(Object? element) {
    if (element is! E) return null;
    var c = _cell(element);
    return c == null ? null : JS<E>('', '#.k', c);
  }

  bool add(E element) {
    if (JS<bool>('!', 'typeof # == "number" && (# & 0x3fffffff) === #',
        element, element, element)) {
      var t = _nums ??= JS('', 'Object.create(null)');
      if (JS('', '#[#]', t, element) != null) return false;
      JS('', '#[#] = #', t, element, _link(element));
      return true;
    }
    var t = _rest ??= JS('', 'new Map()');
    if (JS('', '#.get(#)', t, element) != null) return false;
    if (JS<bool>('!', '# !== #', element, element)) {
      _link(element);
      return true;
    }
    if (element == null) {
      var c = _link(null);
      JS('', '#.set(null, #)', t, c);
      JS('', '#.set(void 0, #)', t, c);
    } else {
      JS('', '#.set(#, #)', t, element, _link(element));
    }
    return true;
  }

  /// A new cell at the end of the list.
  Object _link(Object? element) {
    var last = _last;
    var c = JS<Object>('!', '{k: #, n: null, p: #}', element, last);
    if (last == null) {
      _first = c;
    } else {
      JS('', '#.n = #', last, c);
    }
    _last = c;
    _length++;
    _mods = (_mods + 1) & 0x3fffffff;
    return c;
  }

  void addAll(Iterable<E> objects) {
    for (E element in objects) {
      add(element);
    }
  }

  bool remove(Object? element) {
    Object? c;
    if (JS<bool>('!', 'typeof # == "number" && (# & 0x3fffffff) === #',
        element, element, element)) {
      var t = _nums;
      if (t == null) return false;
      c = JS('', '#[#]', t, element);
      if (c == null) return false;
      JS('', 'delete #[#]', t, element);
    } else {
      var t = _rest;
      if (t == null) return false;
      c = JS('', '#.get(#)', t, element);
      if (c == null) return false;
      JS('', '#.delete(#)', t, element);
      if (element == null) {
        JS('', '#.delete(null)', t);
        JS('', '#.delete(void 0)', t);
      }
    }
    var p = JS('', '#.p', c);
    var n = JS('', '#.n', c);
    if (p == null) {
      _first = n;
    } else {
      JS('', '#.n = #', p, n);
    }
    if (n == null) {
      _last = p;
    } else {
      JS('', '#.p = #', n, p);
    }
    _length--;
    _mods = (_mods + 1) & 0x3fffffff;
    return true;
  }

  void clear() {
    if (_length > 0) {
      _nums = _rest = _first = _last = null;
      _length = 0;
      _mods = (_mods + 1) & 0x3fffffff;
    }
  }
}

/// The iterator of an [IdentitySet]: walks the cells from the first one at
/// creation and throws when the set changed since then.
final class _IdentitySetIterator<E> implements Iterator<E> {
  final IdentitySet<E> _set;
  @notNull
  final int _mods;
  Object? _cell;
  E? _current;

  _IdentitySetIterator(this._set, this._cell) : _mods = _set._mods;

  E get current => _current as E;

  bool moveNext() {
    if (_mods != _set._mods) {
      throw ConcurrentModificationError(_set);
    }
    var c = _cell;
    if (c == null) {
      _current = null;
      return false;
    }
    _current = JS('', '#.k', c);
    _cell = JS('', '#.n', c);
    return true;
  }
}
"##,
    ),
    // A `CustomHashMap` or `CustomHashSet` finds the key in its buckets with
    // the equality it was given and then goes to a JavaScript `Map` or `Set`
    // with the key of the bucket. The equality may keep apart what the
    // JavaScript collection joins: `-0.0` and `0.0` (JS380), and, when
    // `NaN == NaN` is false, each `NaN` (JS382). The JavaScript collection is
    // of a class that keeps `-0` apart and has a key of its own for the
    // `NaN` of each slot of a bucket ([`custom_hash_map_table_js`]): a read,
    // write or removal through a slot that holds a `NaN` takes that key
    // (`nan`), and the removal of a slot removes its key too (`splice`). A
    // key that is no `NaN` pays one `===`.
    (
        None,
        "_internal/js_dev_runtime/private/custom_hash_map.dart",
        "base class CustomHashMap<K, V> extends InternalMap<K, V> {\n",
        concat!(
            "/// The class of [CustomHashMap._map]: a JavaScript `Map` in which `-0` is a\n",
            "/// key apart from `0`, and each `NaN` of a slot of a bucket is a key of its\n",
            "/// own.\n",
            "final Object _customHashMapTable = JS('!', r\'\'\'",
            custom_hash_map_table_js!(),
            "\'\'\');\n\nbase class CustomHashMap<K, V> extends InternalMap<K, V> {\n"
        ),
    ),
    (
        None,
        "_internal/js_dev_runtime/private/custom_hash_map.dart",
        "  final _map = JS('', 'new Map()');\n",
        "  final _map = JS('', 'new #()', _customHashMapTable);\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/custom_hash_map.dart",
        r##"          if (equals(k, key)) {
            V value = JS('', '#.get(#)', _map, k);
"##,
        r##"          if (equals(k, key)) {
            V value = JS('', '#.get(#)', _map,
                JS<bool>('!', '# === #', k, k) ? k : JS('', '#.nan(#, #)', _map, buckets, i));
"##,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/custom_hash_map.dart",
        r##"  void operator []=(K key, V value) {
    var keyMap = _keyMap;
    int hash = JS('!', '# & 0x3fffffff', _hashCode(key));
    var buckets = JS('', '#.get(#)', keyMap, hash);
    if (buckets == null) {
      JS('', '#.set(#, [#])', keyMap, hash, key);
    } else {
      var equals = _equals;
      for (int i = 0, n = JS<int>('!', '#.length', buckets);;) {
        K k = JS('', '#[#]', buckets, i);
        if (equals(k, key)) {
          key = k;
          break;
        }
        if (++i >= n) {
          JS('', '#.push(#)', buckets, key);
          break;
        }
      }
    }
    JS('', '#.set(#, #)', _map, key, value);
"##,
        r##"  void operator []=(K key, V value) {
    var keyMap = _keyMap;
    int hash = JS('!', '# & 0x3fffffff', _hashCode(key));
    var buckets = JS('', '#.get(#)', keyMap, hash);
    // The key in [_map]: that of the slot found, or of the new one.
    Object? slot = key;
    if (buckets == null) {
      buckets = JS('', '[#]', key);
      JS('', '#.set(#, #)', keyMap, hash, buckets);
    } else {
      var equals = _equals;
      for (int i = 0, n = JS<int>('!', '#.length', buckets);;) {
        K k = JS('', '#[#]', buckets, i);
        if (equals(k, key)) {
          slot = JS<bool>('!', '# === #', k, k) ? k : JS('', '#.nan(#, #)', _map, buckets, i);
          break;
        }
        if (++i >= n) {
          JS('', '#.push(#)', buckets, key);
          break;
        }
      }
    }
    if (JS<bool>('!', '# !== #', slot, slot)) {
      slot = JS('', '#.nan(#, #.length - 1)', _map, buckets, buckets);
    }
    JS('', '#.set(#, #)', _map, slot, value);
"##,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/custom_hash_map.dart",
        r##"  V putIfAbsent(K key, V ifAbsent()) {
    var keyMap = _keyMap;
    int hash = JS('!', '# & 0x3fffffff', _hashCode(key));
    var buckets = JS('', '#.get(#)', keyMap, hash);
    if (buckets == null) {
      JS('', '#.set(#, [#])', keyMap, hash, key);
    } else {
      var equals = _equals;
      for (int i = 0, n = JS<int>('!', '#.length', buckets); i < n; i++) {
        K k = JS('', '#[#]', buckets, i);
        if (equals(k, key)) return JS('', '#.get(#)', _map, k);
      }
      JS('', '#.push(#)', buckets, key);
    }
    V value = ifAbsent();
    if (value == null) JS('', '# = null', value); // coerce undefined to null.
    JS('', '#.set(#, #)', _map, key, value);
"##,
        r##"  V putIfAbsent(K key, V ifAbsent()) {
    var keyMap = _keyMap;
    int hash = JS('!', '# & 0x3fffffff', _hashCode(key));
    var buckets = JS('', '#.get(#)', keyMap, hash);
    if (buckets == null) {
      buckets = JS('', '[#]', key);
      JS('', '#.set(#, #)', keyMap, hash, buckets);
    } else {
      var equals = _equals;
      for (int i = 0, n = JS<int>('!', '#.length', buckets); i < n; i++) {
        K k = JS('', '#[#]', buckets, i);
        if (equals(k, key)) {
          return JS('', '#.get(#)', _map,
              JS<bool>('!', '# === #', k, k) ? k : JS('', '#.nan(#, #)', _map, buckets, i));
        }
      }
      JS('', '#.push(#)', buckets, key);
    }
    // The key in [_map] of the new slot, taken before [ifAbsent] may change
    // the bucket.
    Object? slot = JS<bool>('!', '# === #', key, key)
        ? key
        : JS('', '#.nan(#, #.length - 1)', _map, buckets, buckets);
    V value = ifAbsent();
    if (value == null) JS('', '# = null', value); // coerce undefined to null.
    JS('', '#.set(#, #)', _map, slot, value);
"##,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/custom_hash_map.dart",
        r##"        if (equals(k, key)) {
          if (n == 1) {
            JS('', '#.delete(#)', keyMap, hash);
          } else {
            JS('', '#.splice(#, 1)', buckets, i);
          }
          var map = _map;
          V value = JS('', '#.get(#)', map, k);
          JS('', '#.delete(#)', map, k);
"##,
        r##"        if (equals(k, key)) {
          var map = _map;
          Object? slot =
              JS<bool>('!', '# === #', k, k) ? k : JS('', '#.nan(#, #)', map, buckets, i);
          if (n == 1) {
            JS('', '#.delete(#)', keyMap, hash);
          } else {
            JS('', '#.splice(#, #)', map, buckets, i);
          }
          V value = JS('', '#.get(#)', map, slot);
          JS('', '#.delete(#)', map, slot);
"##,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/custom_hash_set.dart",
        "base class CustomHashSet<E> extends InternalSet<E> {\n",
        concat!(
            "/// The class of [CustomHashSet._map]: a JavaScript `Set` in which `-0` is an\n",
            "/// element apart from `0`, and each `NaN` of a slot of a bucket is an\n",
            "/// element of its own.\n",
            "final Object _customHashSetTable = JS('!', r\'\'\'",
            custom_hash_set_table_js!(),
            "\'\'\');\n\nbase class CustomHashSet<E> extends InternalSet<E> {\n"
        ),
    ),
    (
        None,
        "_internal/js_dev_runtime/private/custom_hash_set.dart",
        "  final _map = JS('', 'new Set()');\n",
        "  final _map = JS('', 'new #()', _customHashSetTable);\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/custom_hash_set.dart",
        r##"    var buckets = JS('', '#.get(#)', keyMap, hash);
    if (buckets == null) {
      JS('', '#.set(#, [#])', keyMap, hash, key);
    } else {
      var equals = _equals;
      for (int i = 0, n = JS('!', '#.length', buckets); i < n; i++) {
        E k = JS('', '#[#]', buckets, i);
        if (equals(k, key)) return false;
      }
      JS('', '#.push(#)', buckets, key);
    }
    JS('', '#.add(#)', _map, key);
"##,
        r##"    var buckets = JS('', '#.get(#)', keyMap, hash);
    if (buckets == null) {
      buckets = JS('', '[#]', key);
      JS('', '#.set(#, #)', keyMap, hash, buckets);
    } else {
      var equals = _equals;
      for (int i = 0, n = JS('!', '#.length', buckets); i < n; i++) {
        E k = JS('', '#[#]', buckets, i);
        if (equals(k, key)) return false;
      }
      JS('', '#.push(#)', buckets, key);
    }
    JS('', '#.add(#)', _map,
        JS<bool>('!', '# === #', key, key) ? key : JS('', '#.nan(#, #.length - 1)', _map, buckets, buckets));
"##,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/custom_hash_set.dart",
        r##"        if (equals(k, key)) {
          if (n == 1) {
            JS('', '#.delete(#)', keyMap, hash);
          } else {
            JS('', '#.splice(#, 1)', buckets, i);
          }
          JS('', '#.delete(#)', _map, k);
"##,
        r##"        if (equals(k, key)) {
          Object? slot =
              JS<bool>('!', '# === #', k, k) ? k : JS('', '#.nan(#, #)', _map, buckets, i);
          if (n == 1) {
            JS('', '#.delete(#)', keyMap, hash);
          } else {
            JS('', '#.splice(#, #)', _map, buckets, i);
          }
          JS('', '#.delete(#)', _map, slot);
"##,
    ),
    // The JavaScript `Set` and `Map` behind the other sets and maps compare
    // with `SameValueZero`: they found a `NaN` again and kept one, and kept
    // the zero `0` where the Dart set or map holds the zero added first
    // (JS164). In dart2js a `NaN` equals no element, so the set keeps each one
    // added and finds none, and the same goes for the keys of a map. An
    // object stands for each `NaN` in the JavaScript collection, which notes
    // whether its zero is `-0` when a zero comes in and it had none; its
    // `values` or `keys` and `entries`, the only ways its elements are read,
    // give the `NaN` and the `-0` back, and `LinkedSet.lookup` the `-0`. A key
    // that is neither pays one `===` and one `!==` where it goes in, and the
    // key `0` of a table that holds it a `has(0)`; a collection that never had
    // a `NaN` or a `-0` reads as before.
    (
        None,
        "_internal/js_dev_runtime/private/linked_hash_map.dart",
        "/// A linked hash map implementation based on ES6 Map.\n",
        r##"/// What the JavaScript set or map [table] keeps for [key], a `NaN` or a zero
/// it does not hold yet (the caller tests `key === key && (key !== 0 ||
/// table.has(0))`): an object of its own for each `NaN`, or the zero itself,
/// once the table notes in `$negativeZero` which zero it holds (the first one
/// added stays, as on the VM).
/// From the first `NaN` or `-0` on, `values`, or `keys` and `entries`, give
/// them back.
_oddKey(table, key) => JS('', r'''((t, k) => {
  if (k === k) {
    if (t.has(0)) return k;
    if (1 / k > 0) {
      if (t.$negativeZero === true) t.$negativeZero = false;
      return k;
    }
    t.$negativeZero = true;
  }
  let Nan = t.$nan;
  if (Nan === void 0) {
    Nan = t.$nan = class {};
    let real = (x) =>
        x === 0 ? (t.$negativeZero === true ? -0 : 0) : x instanceof Nan ? NaN : x;
    let wrap = (read, f) => function*() {
      for (let x of read.call(t)) yield f(x);
    };
    if (t instanceof Map) {
      t.keys = wrap(t.keys, real);
      t.entries = wrap(t.entries, (e) => [real(e[0]), e[1]]);
    } else {
      t.values = wrap(t.values, real);
    }
  }
  return k === k ? k : new Nan();
})(#, #)''', table, key);

/// A linked hash map implementation based on ES6 Map.
"##,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/linked_hash_set.dart",
        "    } else if (JS<bool>('!', '#.has(#)', map, key)) {\n      return false;\n    }\n    JS('', '#.add(#)', map, key);\n",
        "    } else if (JS<bool>('!', '#.has(#)', map, key)) {\n      return false;\n    }\n    JS('', '#.add(#)', map,\n        JS<bool>('!', '# === # && (# !== 0 || #.has(0))', key, key, key, map) ? key : _oddKey(map, key));\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/linked_hash_set.dart",
        "      JS('', '#.add(#)', map, key);\n    }\n    if (length != ",
        "      JS('', '#.add(#)', map,\n          JS<bool>('!', '# === # && (# !== 0 || #.has(0))', key, key, key, map) ? key : _oddKey(map, key));\n    }\n    if (length != ",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/linked_hash_map.dart",
        "        key = putLinkedMapKey(key, keyMap);\n      }\n      JS('', '#.set(#, #)', map, key, value);\n",
        "        key = putLinkedMapKey(key, keyMap);\n      }\n      JS('', '#.set(#, #)', map,\n          JS<bool>('!', '# === # && (# !== 0 || #.has(0))', key, key, key, map) ? key : _oddKey(map, key), value);\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/linked_hash_map.dart",
        "      JS('', '#.set(#, #)', _map, key, value);\n",
        "      JS('', '#.set(#, #)', _map,\n          JS<bool>('!', '# === # && (# !== 0 || #.has(0))', key, key, key, _map) ? key : _oddKey(_map, key), value);\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/linked_hash_map.dart",
        "    int length = JS('', '#.size', map);\n    JS('', '#.set(#, #)', map, key, value);\n",
        "    int length = JS('', '#.size', map);\n    JS('', '#.set(#, #)', map,\n        JS<bool>('!', '# === # && (# !== 0 || #.has(0))', key, key, key, map) ? key : _oddKey(map, key), value);\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/linked_hash_map.dart",
        "      value = JS('', 'null');\n    }\n    JS('', '#.set(#, #)', map, key, value);\n",
        "      value = JS('', 'null');\n    }\n    JS('', '#.set(#, #)', map,\n        JS<bool>('!', '# === # && (# !== 0 || #.has(0))', key, key, key, map) ? key : _oddKey(map, key), value);\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/linked_hash_map.dart",
        "    V value = ifAbsent();\n    if (JS<bool>('!', '# === void 0', value)) value = JS<V>('', '#', null);\n    JS('', '#.set(#, #)', map, key, value);\n",
        "    V value = ifAbsent();\n    if (JS<bool>('!', '# === void 0', value)) value = JS<V>('', '#', null);\n    JS('', '#.set(#, #)', map,\n        JS<bool>('!', '# === # && (# !== 0 || #.has(0))', key, key, key, map) ? key : _oddKey(map, key), value);\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/linked_hash_set.dart",
        "      JS('', '#.add(#)', map, key);\n    }\n  }\n",
        "      JS('', '#.add(#)', map,\n          JS<bool>('!', '# === # && (# !== 0 || #.has(0))', key, key, key, map) ? key : _oddKey(map, key));\n    }\n  }\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/linked_hash_set.dart",
        "    return JS('', '#.has(#) ? # : null', _map, key, key);\n",
        "    return JS('', r'#.has(#) ? (# === 0 ? (#.$negativeZero === true ? -0 : 0) : #) : null',\n        _map, key, key, _map, key);\n",
    ),
    // Each mutator of a constant set or map throws, as in dart2js and on the VM. Those
    // that these two classes do not override run the code of a set or map that can
    // change: `removeWhere` that finds nothing returned, and `update` called its callback,
    // or threw that the key is not there (JS405).
    (
        None,
        "_internal/js_dev_runtime/private/linked_hash_set.dart",
        "  bool remove(Object? value) => throw _unsupported();\n",
        "  bool remove(Object? value) => throw _unsupported();\n  void removeAll(Iterable<Object?> elements) => throw _unsupported();\n  void retainAll(Iterable<Object?> elements) => throw _unsupported();\n  void removeWhere(bool test(E element)) => throw _unsupported();\n  void retainWhere(bool test(E element)) => throw _unsupported();\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/linked_hash_map.dart",
        "  V? remove(Object? key) => throw _unsupported();\n",
        "  V? remove(Object? key) => throw _unsupported();\n  V update(K key, V update(V value), {V Function()? ifAbsent}) => throw _unsupported();\n  void updateAll(V update(K key, V value)) => throw _unsupported();\n  void removeWhere(bool test(K key, V value)) => throw _unsupported();\n",
    ),
    // `first =` and `last =` of an empty list throw the error of `first` and `last`, as in
    // dart2js and on the VM, and not that of an index (JS406).
    (
        None,
        "_internal/js_dev_runtime/private/js_array.dart",
        "    if (this.isEmpty) throw IndexError.withLength(0, length, indexable: this);\n    this[0] = element;\n",
        "    if (this.isEmpty) throw IterableElementError.noElement();\n    this[0] = element;\n",
    ),
    (
        None,
        "_internal/js_dev_runtime/private/js_array.dart",
        "    if (this.isEmpty) throw IndexError.withLength(0, length, indexable: this);\n    this[this.length - 1] = element;\n",
        "    if (this.isEmpty) throw IterableElementError.noElement();\n    this[this.length - 1] = element;\n",
    ),
    // `gbind` (the instantiation of a generic function, `f<int>`): the
    // wrapper of one type argument passes it and the arguments as written,
    // instead of a rest array, a `concat` and an `apply` on every call. The
    // generated views of ngx_next call one (`ngx.caster`) for each item of a
    // loop. Called with other counts, it does what the original does.
    (
        Some("DARTFORGE_JSPROD_GBIND_PATCH"),
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "  var result =\n      JS('', '(...args) => #.apply(null, #.concat(args))', f, typeArgs);",
        "  var result = JS<bool>('!', '#.length === 1', typeArgs)\n      ? JS('', '((g, t) => function(a, b) { switch (arguments.length) { case 1: return g(t, a); case 2: return g(t, a, b); case 0: return g(t); default: return g.apply(null, [t, ...arguments]); } })(#, #[0])', f, typeArgs)\n      : JS('', '(...args) => #.apply(null, #.concat(args))', f, typeArgs);",
    ),
    // The hot methods of `JSArray` without inner calls: `add` and
    // `removeLast` test the fixed-length flag where they run (instead of the
    // `checkGrowable` method, a call through a `dartx` symbol), and
    // `isEmpty`/`isNotEmpty` read the JavaScript `length` (instead of the
    // `length` getter, another such call). A method with no call inside is
    // one V8 inlines at its call sites. The same checks, the same errors.
    (
        Some("DARTFORGE_JSPROD_ARRAY_PATCHES"),
        "_internal/js_dev_runtime/private/js_array.dart",
        "  void add(E value) {\n    checkGrowable('add');\n    JS('void', r'#.push(#)', this, value);\n  }",
        "  void add(E value) {\n    if (JS<bool>('!', r'#.fixed$length', this)) {\n      throw UnsupportedError('add');\n    }\n    JS('void', r'#.push(#)', this, value);\n  }",
    ),
    (
        Some("DARTFORGE_JSPROD_ARRAY_PATCHES"),
        "_internal/js_dev_runtime/private/js_array.dart",
        "  E removeLast() {\n    checkGrowable('removeLast');\n    if (length == 0) throw diagnoseIndexError(this, -1);",
        "  E removeLast() {\n    if (JS<bool>('!', r'#.fixed$length', this)) {\n      throw UnsupportedError('removeLast');\n    }\n    if (JS<bool>('!', '#.length === 0', this)) {\n      throw diagnoseIndexError(this, -1);\n    }",
    ),
    (
        Some("DARTFORGE_JSPROD_ARRAY_PATCHES"),
        "_internal/js_dev_runtime/private/js_array.dart",
        "  bool get isEmpty => length == 0;\n\n  @notNull\n  bool get isNotEmpty => !isEmpty;",
        "  bool get isEmpty => JS<bool>('!', '#.length === 0', this);\n\n  @notNull\n  bool get isNotEmpty => JS<bool>('!', '#.length !== 0', this);",
    ),
    // A constant holding `-0.0` is not the one holding `0.0`
    // (`docs/PENDENCIAS.md`, JS45). `dart.const`, `dart.constList`,
    // `dart.constMap` and `dart.constSet` canonicalize through a tree of
    // JavaScript `Map`s whose keys are the field values or elements, and a
    // `Map` key does not separate `-0` from `0` (`SameValueZero`): the
    // second constant became the first, so `1 / const C(-0.0).d` was
    // `Infinity` when `const C(0.0)` came first. A `-0` key goes in as
    // `constants`, the table of the objects, which is never the value of a
    // constant. `NaN` stays one key, as `identical` says of it on the VM.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "Object _lookupNonTerminal(Object map, Object? key) {\n  var result = JS('', '#.get(#)', map, key);",
        "Object _lookupNonTerminal(Object map, Object? key) {\n  if (JS<bool>('!', '# === 0 && 1 / # < 0', key, key)) key = constants;\n  var result = JS('', '#.get(#)', map, key);",
    ),
    // The production file in parts (`emit_js_production::parts`): the
    // emitter's `dart.loadLibrary(library, prefix, "")` receives, after the
    // assembly, the parts of the import in the third argument (`"3,1"`), and
    // the initial file defines `self.$__dfLoad`, which fetches and runs them.
    // The prefix is loaded only once they have run; a failure completes the
    // `Future` with a `DeferredLoadException`, as `dart2js`. Without parts
    // (an empty third argument, or no loader) nothing changes.
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"  if (!_ddcDeferredLoading) {
    var result = JS('', '#.get(#)', deferredImports, libraryUri);
    if (JS<bool>('!', '# === void 0', result)) {
      JS('', '#.set(#, # = new Set())', deferredImports, libraryUri, result);
    }
    JS('', '#.add(#)', result, importPrefix);
    return _ddcNewLoadLibraryTiming ? Future(() {}) : Future.value();
  } else {"##,
        r##"  if (!_ddcDeferredLoading) {
    void markLoaded() {
      var result = JS('', '#.get(#)', deferredImports, libraryUri);
      if (JS<bool>('!', '# === void 0', result)) {
        JS('', '#.set(#, # = new Set())', deferredImports, libraryUri, result);
      }
      JS('', '#.add(#)', result, importPrefix);
    }

    if (targetModule.isNotEmpty &&
        JS<bool>('!', 'typeof self.\$__dfLoad == "function"')) {
      var completer = Completer<void>();
      JS('', 'self.\$__dfLoad(#, #, #)', targetModule, () {
        markLoaded();
        completer.complete();
      }, (String message) {
        completer.completeError(DeferredLoadException(message));
      });
      return completer.future;
    }
    markLoaded();
    return _ddcNewLoadLibraryTiming ? Future(() {}) : Future.value();
  } else {"##,
    ),
    // The text of a native object that has no `toString` of its own. DDC's
    // interceptors take the JavaScript one (`[object DataView]`); those of
    // dart2js, whose answers production gives, take the one of `Object`
    // (`Instance of 'NativeByteData'`). Only the classes themselves change:
    // `ByteBuffer` and `ByteData` here, and the native classes of `dart:html`
    // and its relatives through the superclass that [`WEB_LIBRARIES`] gives
    // them. An object that no class of the program describes keeps the
    // JavaScript text, as in dart2js.
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "final class NativeByteBuffer extends JavaScriptObject implements ByteBuffer {\n",
        r#"final class NativeByteBuffer extends JavaScriptObject implements ByteBuffer {
  String toString() => "Instance of 'NativeByteBuffer'";

"#,
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "final class NativeByteData extends NativeTypedData implements ByteData {\n",
        r#"final class NativeByteData extends NativeTypedData implements ByteData {
  String toString() => "Instance of 'NativeByteData'";

"#,
    ),
    // The read-only views are classes of DDC around the list or the data; in
    // dart2js they are the native classes, marked. Their text and their
    // `runtimeType` are the ones of those.
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  _UnmodifiableByteDataView(ByteData data) : _data = data;\n",
        r#"  _UnmodifiableByteDataView(ByteData data) : _data = data;

  Type get runtimeType => ByteData;

  String toString() => "Instance of 'NativeByteData'";
"#,
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  Uint8List _createList(int length) => Uint8List(length);\n",
        "  Uint8List _createList(int length) => Uint8List(length);\n\n  Type get runtimeType => Uint8List;\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  Int8List _createList(int length) => Int8List(length);\n",
        "  Int8List _createList(int length) => Int8List(length);\n\n  Type get runtimeType => Int8List;\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  Uint8ClampedList _createList(int length) => Uint8ClampedList(length);\n",
        "  Uint8ClampedList _createList(int length) => Uint8ClampedList(length);\n\n  Type get runtimeType => Uint8ClampedList;\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  Uint16List _createList(int length) => Uint16List(length);\n",
        "  Uint16List _createList(int length) => Uint16List(length);\n\n  Type get runtimeType => Uint16List;\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  Int16List _createList(int length) => Int16List(length);\n",
        "  Int16List _createList(int length) => Int16List(length);\n\n  Type get runtimeType => Int16List;\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  Uint32List _createList(int length) => Uint32List(length);\n",
        "  Uint32List _createList(int length) => Uint32List(length);\n\n  Type get runtimeType => Uint32List;\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  Int32List _createList(int length) => Int32List(length);\n",
        "  Int32List _createList(int length) => Int32List(length);\n\n  Type get runtimeType => Int32List;\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  Uint64List _createList(int length) => Uint64List(length);\n",
        "  Uint64List _createList(int length) => Uint64List(length);\n\n  Type get runtimeType => Uint64List;\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  Int64List _createList(int length) => Int64List(length);\n",
        "  Int64List _createList(int length) => Int64List(length);\n\n  Type get runtimeType => Int64List;\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  Int32x4List _createList(int length) => Int32x4List(length);\n",
        "  Int32x4List _createList(int length) => Int32x4List(length);\n\n  Type get runtimeType => Int32x4List;\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  Float32x4List _createList(int length) => Float32x4List(length);\n",
        "  Float32x4List _createList(int length) => Float32x4List(length);\n\n  Type get runtimeType => Float32x4List;\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  Float64x2List _createList(int length) => Float64x2List(length);\n",
        "  Float64x2List _createList(int length) => Float64x2List(length);\n\n  Type get runtimeType => Float64x2List;\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  Float32List _createList(int length) => Float32List(length);\n",
        "  Float32List _createList(int length) => Float32List(length);\n\n  Type get runtimeType => Float32List;\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  Float64List _createList(int length) => Float64List(length);\n",
        "  Float64List _createList(int length) => Float64List(length);\n\n  Type get runtimeType => Float64List;\n",
    ),
    // The buffer of a read-only view is an object of a class in dart2js too, with
    // another name.
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "final class _UnmodifiableByteBufferView implements ByteBuffer {\n  final ByteBuffer _data;\n\n  _UnmodifiableByteBufferView(ByteBuffer data) : _data = data;\n",
        "final class _UnmodifiableNativeByteBufferView implements ByteBuffer {\n  final ByteBuffer _data;\n\n  _UnmodifiableNativeByteBufferView(ByteBuffer data) : _data = data;\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  ByteBuffer get buffer => _UnmodifiableByteBufferView(_data.buffer);\n\n  void _unsupported() {\n    throw UnsupportedError(\"An UnmodifiableByteDataView may not be modified\");\n",
        "  ByteBuffer get buffer => _UnmodifiableNativeByteBufferView(_data.buffer);\n\n  void _unsupported() {\n    throw UnsupportedError(\"An UnmodifiableByteDataView may not be modified\");\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "  TD asUnmodifiableView() => unsafeCast<TD>(this);\n\n  ByteBuffer get buffer => _UnmodifiableByteBufferView(_data.buffer);\n",
        "  TD asUnmodifiableView() => unsafeCast<TD>(this);\n\n  ByteBuffer get buffer => _UnmodifiableNativeByteBufferView(_data.buffer);\n",
    ),
    (
        NATIVE_TEXT,
        "_internal/js_dev_runtime/private/interceptors.dart",
        "/// Interceptor base class for JavaScript objects not recognized as some more\n/// specific native type.\n",
        r#"/// Superclass, in production, of the native classes of `dart:html` and its
/// relatives, for the text that dart2js gives their objects.
class NativeWebObject extends JavaScriptObject {
  const NativeWebObject();

  String toString() =>
      "Instance of '${dart.typeName(dart.getReifiedType(this))}'";
}

/// Interceptor base class for JavaScript objects not recognized as some more
/// specific native type.
"#,
    ),
    // An object of JavaScript without a class in Dart (a `Map`, `{}`, a
    // function): in dart2js its `runtimeType` is `JSObject` and the texts of
    // the errors have the name of its constructor; in DDC both are
    // `LegacyJavaScriptObject`. Every use has the form
    // `isForeignObject(x) ? foreign…(…) : …`: without code that can bring such
    // an object the world holds these functions and the use leaves the text
    // (`dartforge_world::held_text`, `strip_held_texts` in
    // `emit_js_production/src/own_sdk.rs`).
    (
        FOREIGN_TEXT,
        "_internal/js_dev_runtime/private/ddc_runtime/runtime.dart",
        "        JSNumNotInt,\n",
        "        JSNumNotInt,\n        JSObject,\n",
    ),
    (
        FOREIGN_TEXT,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        "  return rti.createRuntimeType(JS<rti.Rti>('!', '#', getReifiedType(obj)));\n}\n",
        r#"  return isForeignObject(obj)
      ? foreignRuntimeType()
      : rti.createRuntimeType(JS<rti.Rti>('!', '#', getReifiedType(obj)));
}

/// Whether [obj] is an object or a function of JavaScript without a class in
/// Dart.
bool isForeignObject(obj) => JS<bool>('!', 'typeof # == "function"', obj)
    ? JS<bool>('!', '#[#] == null', obj, JS_GET_NAME(JsGetName.SIGNATURE_NAME))
    : JS<bool>('!', '# != null && typeof # == "object" && !(# instanceof #)',
              obj, obj, obj, JS_CLASS_REF(Object)) &&
          identical(getReifiedType(obj), TYPE_REF<LegacyJavaScriptObject>());

Type foreignRuntimeType() => JSObject;

/// The class that dart2js gives [obj], for which [isForeignObject] holds.
String foreignTypeName(obj) => JS<String>(
    '!',
    '((o, p) => typeof o == "function" ? "JavaScriptFunction" : (p == null || p === Object.prototype ? "Plain" : "Unknown") + "JavaScriptObject")(#, Object.getPrototypeOf(#))',
    obj,
    obj);

/// The text of [obj] in an error: an `UnknownJavaScriptObject` has the name of
/// its tag or of its constructor, if they are not empty nor `Object`
/// (`Primitives.objectTypeName` of dart2js).
String foreignSafeText(obj) => JS<String>(
    '!',
    r"""((o, n, t, c) => "Instance of '" + (n[0] != "U" ? n :
  (t = Object.prototype.toString.call(o).slice(8, -1)) != "Object" && t ||
  typeof (c = o.constructor) == "function" && typeof c.name == "string" && c.name != "Object" && c.name ||
  n) + "'")(#, #)""",
    obj,
    foreignTypeName(obj));

/// The text of the function [f] of JavaScript, which may be the one of a Dart
/// function (`toJS`): `js_allow_interop_patch.dart` keeps it in [f].
String foreignFunctionText(f) {
  final closure = JS(
      '',
      r'#[Object.getOwnPropertySymbols(#).find((s) => String(s) == "Symbol(_$dart_dartClosure)")]',
      f,
      f);
  return closure == null
      ? JS<String>('!', 'String(#)', f)
      : 'JavaScript function for $closure';
}
"#,
    ),
    // `runtimeType` of a list is the class of the value, as in dart2js: the
    // text is `JSArray<int>`, also in the message of a failed cast, and it is
    // not equal to `List<int>`.
    (
        LIST_TYPE,
        "_internal/js_dev_runtime/private/js_array.dart",
        "  Type get runtimeType => List<E>;\n",
        "  Type get runtimeType => JSArray<E>;\n",
    ),
    // The values of JavaScript have the interceptor and the text that dart2js
    // gives them. An error and a `String`, `Number`, `Boolean`, `Symbol` or
    // `BigInt` object are objects without a class in Dart, with the text of
    // `String(x)`; in DDC the errors are `NativeError`, `JSRangeError` and
    // `JSNoSuchMethodError` (a Dart `Error`), and `new String("s")` is a
    // `JSString` whose `toString` is no `String`. Such an object reads
    // `_objectType`, which the prototypes of the five primitives do not have:
    // a primitive value does no more work than before.
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        r#"    JS('', '#[#] = #', jsProto, _extensionType, dartExtType);
"#,
        r#"    JS('', '#[#] = #', jsProto, _extensionType, dartExtType);
    if (!JS<bool>('!', r'/^(String|Number|Boolean|Symbol|BigInt)$/.test(#.name)', jsType)) {
      JS('', '#[#] = #', jsProto, _objectType, dartExtType);
    }
"#,
    ),
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        r#"final _extensionType = JS('', 'Symbol("extensionType")');
"#,
        r#"final _extensionType = JS('', 'Symbol("extensionType")');

/// [_extensionType] for an object: a `String` object has none.
final _objectType = JS('', 'Symbol("objectType")');
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        r#"  if (JS('!', '#[#] != null', obj, _extensionType)) return false;

  // Exclude record types.
"#,
        r#"  if (JS('!', '#[#] != null', obj, _objectType)) return false;

  // Exclude record types.
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/rtti.dart",
        r#"          (JS('', '#[#]', obj, _extensionType) != null &&
              !JS('', '#.call(#, #)', hOP, obj, _extensionType))) {
"#,
        r#"          (JS('', '#[#]', obj, _objectType) != null &&
              !JS('', '#.call(#, #)', hOP, obj, _objectType))) {
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/rtti.dart",
        r#"        if (!JS('', '#.call(#, #)', hOP, obj, _extensionType)) {
          classRef = JS('', '#[#]', obj, _extensionType);
        }
"#,
        r#"        // Production: only an object can be a prototype.
        if (JS<bool>('!', 'typeof # != "object"', obj)) {
          classRef = JS('', '#[#]', obj, _extensionType);
        } else if (!JS('', '#.call(#, #)', hOP, obj, _objectType)) {
          classRef = JS('', '#[#]', obj, _objectType);
        }
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/interceptors.dart",
        r#"@JsPeerInterface(name: 'Error')
class NativeError "#,
        r#"class NativeError "#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/interceptors.dart",
        r#"@JsPeerInterface(name: 'TypeError')
class JSNoSuchMethodError "#,
        r#"class JSNoSuchMethodError "#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/interceptors.dart",
        r#"@JsPeerInterface(name: 'RangeError')
class JSRangeError "#,
        r#"class JSRangeError "#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/js_string.dart",
        r#"  String toString() => this;
"#,
        r#"  // Production: only a `String` object gets here (`dart.str`).
  String toString() => JS<String>('!', 'String(#)', this);
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/js_number.dart",
        r#"    if (this == 0 && JS<bool>('!', '(1 / #) < 0', this)) {
      return '-0.0';
"#,
        r#"    if (JS<bool>('!', '# === 0 && 1 / # < 0', this, this)) {
      return '-0.0';
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r#"  if (JS<bool>('!', '# !== void 0', probe)) {
    return JS('', '#.call(#)', probe, obj);
  }
"#,
        r#"  if (JS<bool>('!', 'typeof # == "function"', probe)) {
    return JS('', '#.call(#)', probe, obj);
  }
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r#"  return JS('', '#.toString()', obj);
"#,
        r#"  return JS('', 'String(#)', obj);
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r#"  final result = JS<bool>('!', '# !== void 0', probe)
"#,
        r#"  final result = JS<bool>('!', 'typeof # == "function"', probe)
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r#"      : JS('', '#.toString()', obj);
"#,
        r#"      : JS('', 'String(#)', obj);
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r#"  if (JS<bool>('!', '# !== void 0', probe)) {
    // If this object has a Dart toString method, call it.
"#,
        r#"  if (JS<bool>('!', 'typeof # == "function"', probe)) {
    // If this object has a Dart toString method, call it.
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r#"  var result = JS('', '#.toString()', obj);
"#,
        r#"  var result = JS('', 'String(#)', obj);
"#,
    ),
    // The error that Dart code catches when JavaScript throws, as in dart2js
    // (`unwrapException`): a `TypeError` whose message says that a member of
    // `null` was read is a `NullError`, one about a missing method is a
    // `JsNoSuchMethodError` and another one an `UnknownJsTypeError`; a
    // `RangeError` is an `ArgumentError`. The Dart error is kept in the one of
    // JavaScript, so that `rethrow` gives the same object. An error that does
    // not come from a `throw` (a rejected promise) stays as it is.
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        r#"      return dartStackOverflowError;
    }
  }
  // Otherwise return the original object.
  return error;
}
"#,
        r#"      return dartStackOverflowError;
    }
    var dartError = _fromJavaScriptError(error);
    if (dartError == null) return error;
    JS('', '#[#] = #', error, _thrownValue, dartError);
    JS('', '#[#] = #', dartError, _jsError, error);
    return dartError;
  }
  return NullThrownFromJavaScriptException(error);
}

/// The Dart error of [error], if it is a `TypeError` or a `RangeError`.
Error? _fromJavaScriptError(Object error) {
  if (JS<bool>('!', '# instanceof TypeError', error)) {
    var message = JS<Object?>('', '#.message', error);
    var missing = JS<Object?>('', '#(#)', _decodeTypeError ??= _typeErrorDecoder(), message);
    if (missing == null) {
      return UnknownJsTypeError(message is String ? message : '');
    }
    return JS<bool>('!', '#.length == 0', missing)
        ? NullError()
        : JsNoSuchMethodError(message, JS('', '#[0]', missing), JS('', '#[1]', missing));
  }
  if (JS<bool>('!', '# instanceof RangeError', error)) {
    return ArgumentError(JS('', r'''((e) => {
      try { return String(e).replace(/^RangeError:\s*/, ""); } catch (_) { return null; }
    })(#)''', error));
  }
  return null;
}

/// `TypeErrorDecoder` of dart2js: what the message of a `TypeError` says, with
/// the patterns taken from the messages of the engine that runs. `[]` for a
/// member of `null` or `undefined`, the name of the method and the receiver for
/// a missing method, `null` for another message. `this` and `arguments` are the
/// names that no minifier changes. A pattern is the fixed parts of a message,
/// looked for from the last one: what a greedy `([^]*)` between them matches,
/// in a time that only grows with the length of the message.
/// The methods of strings are in brackets: the closed world takes a name after
/// a dot for a call of any member with it, such as `List.lastIndexOf`.
/// Made for the first `TypeError`, as in dart2js: it throws nine errors.
Object? _decodeTypeError;

Object _typeErrorDecoder() => JS('!', r'''(() => {
  "use strict";
  const text = {toString: () => "$receiver$"},
    call = function() { return this.$method$(arguments); },
    read = function() { return this.$method$; };
  const patterns = [
    [call, text],
    [call, {$method$: null, toString: text.toString}],
    [call, null],
    [function() { return null.$method$(arguments); }],
    [call, void 0],
    [function() { return (void 0).$method$(arguments); }],
    [read, null],
    [read, void 0],
    [function() { return (void 0).$method$; }]
  ];
  for (let i = 0; i < 9; i++) {
    const [fail, self] = patterns[i];
    try {
      fail.call(self);
    } catch (e) {
      patterns[i] = String(e.message)["split"](/(\$\w+\$|\b(?:this|arguments)\b)/);
    }
  }
  return (message) => {
    const m = `${message}`;
    for (let i = 0; i < 9; i++) {
      const p = patterns[i], found = {};
      let end = m.length, k = p.length - 1;
      for (; k >= 0; k -= 2) {
        const size = p[k].length,
          at = k ? m["lastIndexOf"](p[k], end - size) : m["indexOf"](p[0]);
        if (at < 0 || at + size > end) break;
        if (p[k + 1] && !(p[k + 1] in found)) found[p[k + 1]] = m["slice"](at + size, end);
        end = at;
      }
      if (k < 0) return i > 1 ? [] : [i ? "call" : found.$method$, found.$receiver$];
    }
    return null;
  };
})()''');

/// A member of `null` was used in JavaScript.
class NullError extends TypeError implements NoSuchMethodError {
  String toString() => 'Null check operator used on a null value';
}

/// A method that a JavaScript object does not have was called.
class JsNoSuchMethodError extends Error implements NoSuchMethodError {
  final Object? _message;
  final String? _method;
  final String? _receiver;

  JsNoSuchMethodError(this._message, this._method, this._receiver);

  String toString() {
    if (_method == null) return 'NoSuchMethodError: $_message';
    if (_receiver == null) {
      return "NoSuchMethodError: method not found: '$_method' ($_message)";
    }
    return "NoSuchMethodError: "
        "method not found: '$_method' on '$_receiver' ($_message)";
  }
}

/// Another `TypeError` of JavaScript.
class UnknownJsTypeError extends Error {
  final String _message;

  UnknownJsTypeError(this._message);

  String toString() => _message.isEmpty ? 'Error' : 'Error: $_message';
}

/// JavaScript threw `null` or `undefined`.
class NullThrownFromJavaScriptException implements Exception {
  final Object? _irritant;

  NullThrownFromJavaScriptException(this._irritant);

  String toString() {
    String description =
        JS<bool>('!', '# === null', _irritant) ? 'null' : 'undefined';
    return "Throw of null ('$description' from JavaScript)";
  }
}
"#,
    ),
    // An object that JavaScript threw has its class from there on
    // (`Ctx::admits_any_object`).
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        "    if (dartError == null) return error;\n",
        r##"    if (dartError == null) {
      return JS_GET_FLAG('HOST_VALUES') ? adoptHost(error) : error;
    }
"##,
    ),
    // The trace of a value without `stack` is empty.
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        r#"    return _StackTrace.missing(error);
"#,
        r#"    return _StackTrace(error);
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        r#"      trace = e is NativeError ? e.dartStack() : JS<String>('', '#.stack', e);
"#,
        r#"      trace = JS<String?>('', '#.stack', e) ?? '';
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        r#"    if (trace.isEmpty || _jsObjectMissingTrace != null) {
      String jsToString;
      try {
        jsToString = JS('', '"" + #', _jsObjectMissingTrace);
      } catch (_) {
        jsToString = '<error converting JS object to string>';
      }
      trace = 'Non-error `$jsToString` thrown by JS does not have stack trace.'
          '\nCaught in Dart at:\n\n$trace';
    }
"#,
        r#"    // Nothing more, as in dart2js.
"#,
    ),
    // A frozen object can be thrown, and has the same hash code each time. The
    // code of a class is strict, where the write to such an object throws.
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/errors.dart",
        r#"          error[#] = this;
"#,
        r#"          try { error[#] = this; } catch (_) {}
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/patch/core_patch.dart",
        r#"    JS('void', r'#[#] = #', object, dart.identityHashCode_, hash);
"#,
        r#"    if (JS<bool>('!', '!Object.isExtensible(#)', object)) return 0;
    JS('void', r'#[#] = #', object, dart.identityHashCode_, hash);
"#,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/patch/core_patch.dart",
        "import 'dart:_foreign_helper' show JS;\n",
        "import 'dart:_foreign_helper' show JS, JS_GET_FLAG;\n",
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/patch/core_patch.dart",
        r#"  if (hash == null) {
    hash = JS<int>('!', '(Math.random() * 0x3fffffff) | 0');
"#,
        r#"  if (hash == null) {
    if (JS_GET_FLAG('HOST_VALUES') && dart.isHostObject(object)) {
      return dart.hostIdentityHashCode(object);
    }
    hash = JS<int>('!', '(Math.random() * 0x3fffffff) | 0');
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/interceptors.dart",
        r#"  int get hashCode => this ? (2 * 3 * 23 * 3761) : (269 * 811);
"#,
        r#"  int get hashCode => JS<bool>('!', '#', this) ? (2 * 3 * 23 * 3761) : (269 * 811);
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r#"  return bind(obj, 'toString', null);
"#,
        r#"  if (JS<bool>('!', '# instanceof #', obj, JS_CLASS_REF(Object))) {
    return bind(obj, 'toString', null);
  }
  final tear = JS<String Function()>('!', '() => String(#)', obj);
  JS('', '#._boundObject = #', tear, obj);
  JS('', '#._boundMethod = "toString"', tear);
  return tear;
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r#"  return tearoff(obj, null, 'toString');
"#,
        r#"  if (JS<bool>('!', '# instanceof #', obj, JS_CLASS_REF(Object))) {
    return tearoff(obj, null, 'toString');
  }
  final tear = JS<Object>('!', '() => String(#)', obj);
  JS('', '#._boundObject = #', tear, obj);
  JS('', '#._boundName = "toString"', tear);
  JS('', '#._boundMethodTarget = "toString"', tear);
  return tear;
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/runtime.dart",
        r#"        LegacyJavaScriptObject,
"#,
        r#"        LegacyJavaScriptObject,
        JSObject,
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r#"final identityHashCode_ = JS<Object>('!', 'Symbol("_identityHashCode")');
"#,
        r#"final identityHashCode_ = JS<Object>('!', 'Symbol("_identityHashCode")');

/// Whether [obj], a value of a primitive type, is an object of JavaScript, such
/// as `new String("s")`.
bool isObjectOfPrimitive(obj) => JS<bool>('!', 'typeof # == "object"', obj);

/// The type of an object of JavaScript without a class in Dart.
Type foreignObjectType() => JSObject;
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/js_string.dart",
        r#"  Type get runtimeType => String;
"#,
        r#"  Type get runtimeType =>
      dart.isObjectOfPrimitive(this) ? dart.foreignObjectType() : String;
"#,
    ),
    (
        JS_VALUES,
        "_internal/js_dev_runtime/private/interceptors.dart",
        r#"  Type get runtimeType => bool;
"#,
        r#"  Type get runtimeType =>
      dart.isObjectOfPrimitive(this) ? dart.foreignObjectType() : bool;
"#,
    ),
    (
        FOREIGN_TEXT,
        "_internal/js_dev_runtime/patch/core_patch.dart",
        "  Type get runtimeType =>\n      rti.createRuntimeType(JS<rti.Rti>('!', '#', dart.getReifiedType(this)));\n",
        "  Type get runtimeType => dart.isForeignObject(this)\n      ? dart.foreignRuntimeType()\n      : rti.createRuntimeType(JS<rti.Rti>('!', '#', dart.getReifiedType(this)));\n",
    ),
    (
        FOREIGN_TEXT,
        "_internal/js_dev_runtime/private/js_helper.dart",
        "    return \"Instance of '${dart.typeName(dart.getReifiedType(obj))}'\";\n",
        "    return dart.isForeignObject(obj)\n        ? dart.foreignSafeText(obj)\n        : isReadOnlyView(obj)\n        ? readOnlyViewSafeText(obj)\n        : \"Instance of '${dart.typeName(dart.getReifiedType(obj))}'\";\n",
    ),
    (
        FOREIGN_TEXT,
        "_internal/js_dev_runtime/private/interceptors.dart",
        "      return 'Dart class: ${JS<String>('!', '#.name', this)}';\n    }\n    return JS<String>(",
        "      return 'Dart class: ${JS<String>('!', '#.name', this)}';\n    }\n    return dart.isForeignObject(this) ? dart.foreignFunctionText(this) : JS<String>(",
    ),
    (
        FOREIGN_TEXT,
        "_internal/js_shared/lib/rti.dart",
        "import 'dart:_recipe_syntax';\n",
        "import 'dart:_recipe_syntax';\nimport 'dart:_native_typed_data' show isNativeData;\nimport 'dart:_runtime' as foreign show foreignTypeName, isForeignObject;\n",
    ),
    (
        FOREIGN_TEXT,
        "_internal/js_shared/lib/rti.dart",
        "        \" type '${objectTypeDescription}'\"\n",
        "        \" type '${foreign.isForeignObject(object) ? foreign.foreignTypeName(object) : objectTypeDescription}'\"\n",
    ),
    (
        FOREIGN_TEXT,
        "_internal/js_dev_runtime/private/interceptors.dart",
        "  Type get runtimeType =>\n      rti.createRuntimeType(JS<rti.Rti>('!', '#', dart.getReifiedType(this)));\n",
        "  Type get runtimeType => dart.isForeignObject(this)\n      ? dart.foreignRuntimeType()\n      : rti.createRuntimeType(JS<rti.Rti>('!', '#', dart.getReifiedType(this)));\n",
    ),
    (
        FOREIGN_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "import 'dart:_foreign_helper' show JS;\n",
        "import 'dart:_foreign_helper' show JS, JS_CLASS_REF, JS_GET_FLAG;\n",
    ),
    // The type of typed data in the message of a failed cast and in the type of
    // a record is its `runtimeType`: in dart2js the classes have the interface
    // `TrustedGetRuntimeType`, in DDC they do not. The native ones do not get it
    // here: the test of an interface brings to the file every native class that
    // has it.
    (
        FOREIGN_TEXT,
        "_internal/js_shared/lib/rti.dart",
        "  if (object is helper.TrustedGetRuntimeType) {\n",
        "  if (isNativeData(object) || object is helper.TrustedGetRuntimeType) {\n",
    ),
    (
        FOREIGN_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "        Returns,\n        diagnoseIndexError,\n",
        "        Returns,\n        TrustedGetRuntimeType,\n        diagnoseIndexError,\n",
    ),
    (
        FOREIGN_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "FixedLengthListMixin<Float32x4>\n    implements Float32x4List {\n",
        "FixedLengthListMixin<Float32x4>\n    implements Float32x4List, TrustedGetRuntimeType {\n",
    ),
    (
        FOREIGN_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "FixedLengthListMixin<Int32x4>\n    implements Int32x4List {\n",
        "FixedLengthListMixin<Int32x4>\n    implements Int32x4List, TrustedGetRuntimeType {\n",
    ),
    (
        FOREIGN_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "FixedLengthListMixin<Float64x2>\n    implements Float64x2List {\n",
        "FixedLengthListMixin<Float64x2>\n    implements Float64x2List, TrustedGetRuntimeType {\n",
    ),
    (
        FOREIGN_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "final class _UnmodifiableByteDataView implements ByteData {\n",
        "final class _UnmodifiableByteDataView implements ByteData, TrustedGetRuntimeType {\n",
    ),
    // `Error.safeToString` of a read-only view: in dart2js it is the native
    // object itself, marked; DDC wraps it in a class of its own. The SIMD
    // lists have such classes in dart2js too.
    (
        FOREIGN_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "mixin _UnmodifiableTypedListMixin<N, L extends List<N>, TD extends TypedData> {\n",
        r#"/// Whether [obj] is a read-only view that dart2js has no class for.
bool isReadOnlyView(obj) =>
    obj is _UnmodifiableByteDataView ||
    obj is _UnmodifiableTypedListMixin &&
        obj is! Float32x4List &&
        obj is! Int32x4List &&
        obj is! Float64x2List;

/// Its text, with the name of its class in dart2js.
String readOnlyViewSafeText(obj) => "Instance of 'Native${obj.runtimeType}'";

/// Whether [obj] is a list, a view or a buffer of JavaScript (all have a
/// `byteLength`, which an object of a Dart class may have too): its class has
/// the interface `TrustedGetRuntimeType` in dart2js.
bool isNativeData(obj) => JS_GET_FLAG('HOST_VALUES')
    ? JS<bool>(
        '!',
        'typeof # == "object" && # !== null && !(# instanceof #)'
            ' && (ArrayBuffer.isView(#) || #(#))',
        obj, obj, obj, JS_CLASS_REF(Object), obj, _isBuffer, obj)
    : JS<bool>('!', '# != null && #.byteLength != null && !(# instanceof #)',
        obj, obj, obj, JS_CLASS_REF(Object));

/// Whether an object is a buffer, of any window and whatever its tag: the getter of
/// the length of one works on no other object. It throws for the others, so what has
/// no such member is answered before.
final _isBuffer = JS('', r'''((...types) => {
  const lengths = types.filter((type) => type).map((type) => Object.getOwnPropertyDescriptor(type.prototype, "byteLength").get);
  const works = (length, object) => {
    try {
      length.call(object);
      return true;
    } catch (_) {
      return false;
    }
  };
  return (object) => {
    try {
      if (!("byteLength" in object)) return false;
    } catch (_) {
      return false;
    }
    return lengths.some((length) => works(length, object));
  };
})(globalThis.ArrayBuffer, globalThis.SharedArrayBuffer)''');

mixin _UnmodifiableTypedListMixin<N, L extends List<N>, TD extends TypedData>
    implements TrustedGetRuntimeType {
"#,
    ),
    // What is not an object of Dart, in a program that can have one of another
    // realm or a `Proxy`. DDC reads the members and the class of an object as
    // properties with a symbol, and the `get` trap of a proxy can answer any
    // value: here they are read from the prototype, with the object as the
    // receiver. Whether it is a list is what the engine says, as in dart2js. An
    // object of Dart only pays the `instanceof`. `HOST_VALUES` is `true` in a
    // program with JavaScript interop, and in one that only has the DOM if it
    // reads a member whose value the scripts of the page choose
    // (`dartforge_world::World::host_values_seen`).
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        r##"bool isJsInterop(obj) {
"##,
        r##"/// Whether [obj], which is not null, is an object or a function of JavaScript, or
/// a function of Dart.
bool isHostObject(obj) => JS<bool>(
    '!',
    '(typeof # == "object" || typeof # == "function") && !(# instanceof #)',
    obj,
    obj,
    obj,
    JS_CLASS_REF(Object));

/// The type of [f] if it is a function of Dart. A proxy answers any value for the
/// key, or throws.
Object? functionType(f) {
  try {
    final type = JS('', '#[#]', f, JS_GET_NAME(JsGetName.SIGNATURE_NAME));
    if (JS<bool>('!', '# instanceof #', type, JS_CLASS_REF(rti.Rti))) return type;
  } catch (_) {}
  return null;
}

/// The member [symbol] that the prototype of [obj], an object of JavaScript, has.
_hostMember(obj, symbol) => JS('',
    'Reflect.get(Object(Object.getPrototypeOf(#)), #, #)', obj, symbol, obj);

/// The class that the prototype of [obj], an object of JavaScript, has under [key],
/// for a dynamic access; or its own when [obj] is the prototype of a native class. A
/// proxy may answer any value for the key, so [obj] itself is asked last, and only for
/// its own property.
_hostPeer(obj, key) {
  final classRef = _hostMember(obj, key);
  if (classRef != null) {
    // An object that only inherits from an array is not one.
    return JS<bool>('!', '# === # && !Array.isArray(#)', classRef,
            JS_CLASS_REF(JSArray), obj)
        ? null
        : classRef;
  }
  try {
    return JS('', '#.call(#, #) ? #[#] : null', hOP, obj, key, obj, key);
  } catch (_) {
    return null;
  }
}

/// The native class of [obj], an object or a function of JavaScript, or null.
_hostClass(obj) {
  if (JS<bool>('!', 'typeof # == "function"', obj)) {
    return functionType(obj) == null ? null : JS_CLASS_REF(JSFunction);
  }
  if (JS<bool>('!', 'Array.isArray(#)', obj)) {
    knownArray(obj);
    return JS_CLASS_REF(JSArray);
  }
  if (JS<bool>('!', '"BYTES_PER_ELEMENT" in Object(Object.getPrototypeOf(#))', obj)) {
    // Typed data, or an object that only inherits from it.
    _knownView(obj);
    return JS('', '#.list(#)', _nativeClassByTag, obj);
  }
  var classRef = _hostMember(obj, _objectType);
  if (classRef == null) classRef = JS('', '#(#)', _nativeClassByTag, obj);
  if (classRef == null) return null;
  // A native prototype, or an object that only inherits from an array.
  return JS<bool>('!', '#.call(#, #) || # === #', hOP, obj, _objectType, classRef,
          JS_CLASS_REF(JSArray))
      ? null
      : classRef;
}

/// Gives [obj], if it is typed data, the members of Dart of its kind if it does not
/// have them: its prototype may be the one of another kind.
void _knownView(obj) {
  final type = JS('', '#.list(#)', _nativeClassByTag, obj);
  if (type != null && JS<bool>('!', '#[#] !== #', obj, _objectType, type)) {
    JS('', '#(#)', _nativeClassByTag, obj);
  }
}

/// Gives [obj], an array, the members of Dart if it does not have them because it
/// is of another window. A proxy may throw in both steps, and is an array anyway.
void knownArray(obj) {
  try {
    if (JS<bool>('!', '# instanceof Array', obj)) return;
  } catch (_) {}
  adoptArray(obj);
}

/// [knownArray] for an array that is not known to be of this window.
void adoptArray(obj) {
  try {
    JS('', '#(#)', _nativeClassByTag, obj);
  } catch (_) {}
}

/// Gives [obj] its class, if it is an object of JavaScript that does not have it
/// yet: one of another window, or of a class without a global constructor. The
/// result is [obj]. The emitter calls it where a web library gets an object that
/// is a list, a map or a rectangle (`Ctx::adopts_result`).
adoptNative(obj) {
  try {
    if (JS<bool>('!', '# != null && #[#] == null && !(# instanceof #)', obj, obj,
        _objectType, obj, JS_CLASS_REF(Object))) {
      JS('', '#(#)', _nativeClassByTag, obj);
    }
  } catch (_) {
    // A proxy that throws has no class.
  }
  return obj;
}

/// The member [name] of [obj], an object of a class of the browser, where the read gave
/// null: the object may have no class yet. A member that is there is not read again.
adoptRead(obj, name) => JS<bool>('!', '# in Object(#)', name, obj)
    ? null
    : JS('', '#[#]', adoptNative(obj), name);

/// `true` on the arrays of this window and on the objects of Dart, which need no class
/// ([registerExtension] puts it there), and `false` on a record, whose fields may.
final _readyProperty = JS('', 'Symbol("ready")');

/// [adoptNative] where a value becomes a type of Dart and nothing checks it
/// (`Ctx::adoption`). It is almost always an array of this window, and the engine
/// reads one property of it together with the first use of the value. The rest is in
/// another function: with a longer body the engine keeps the call.
adoptCast(obj) {
  if (JS<bool>('!', '# == null', obj)) return obj;
  try {
    if (JS<bool>('!', '#[#] === true', obj, _readyProperty)) return obj;
  } catch (_) {
    // A proxy that throws: what nothing checks does not throw here.
    return obj;
  }
  return _adoptOther(obj);
}

/// [obj], which JavaScript gives to the program under a type that any object may have
/// (`Ctx::admits_any_object`): an array or typed data of another window gets its class,
/// from the prototype that its window has. The first question reads nothing of an object
/// that is neither, which may be a `Proxy` that counts.
adoptHost(obj) {
  try {
    if (JS<bool>('!', 'Array.isArray(#) ? #[#] !== true : ArrayBuffer.isView(#)', obj,
            obj, _readyProperty, obj) &&
        JS<bool>('!', '#[#] == null', obj, _objectType)) {
      JS('', '#.enters(#)', _nativeClassByTag, obj);
    }
  } catch (_) {
    // A proxy that throws, or that was revoked.
  }
  return obj;
}

/// [adoptCast] for a value of a type variable, or of a type of record: a field of
/// a record may be such an object too.
adoptValue(obj) {
  if (JS<bool>('!', 'typeof # != "object" || # === null', obj, obj)) return obj;
  try {
    if (JS<bool>('!', '#[#] === true', obj, _readyProperty)) return obj;
  } catch (_) {
    return obj;
  }
  return _adoptSlow(obj);
}

_adoptSlow(obj) => _isRecord(obj) ? _adoptFields(obj) : _adoptOther(obj);

_adoptOther(obj) {
  try {
    if (JS<bool>('!', 'typeof # == "object" && !(# instanceof #)', obj, obj,
        JS_CLASS_REF(Object))) {
      if (JS<bool>('!', 'ArrayBuffer.isView(#)', obj)) _knownView(obj);
      adoptNative(obj);
    }
  } catch (_) {
    // A proxy that throws.
  }
  return obj;
}

/// Whether [obj] is a record.
bool _isRecord(obj) {
  try {
    return JS<bool>(
        '!',
        'typeof # == "object" && # !== null && # instanceof # && #[#] !== void 0',
        obj,
        obj,
        obj,
        JS_CLASS_REF(Object),
        obj,
        valuesProperty);
  } catch (_) {
    return false;
  }
}

/// The records inside another one whose fields [_adoptFields] has seen.
final _seenRecords = JS('', 'new WeakSet()');

/// [adoptValue] for the fields of [record]. A record inside it is seen once in the
/// program, since its fields do not change, and without recursion: it may be deep. The
/// fields of [record] itself are read each time: they are few, and a look in the set
/// costs more.
_adoptFields(record) {
  var inner = JS('', 'null');
  void visit(record) {
    try {
      final values = JS<JSArray>('!', '#[#]', record, valuesProperty);
      for (var i = 0; i < values.length; ++i) {
        final value = JS('', '#[#]', values, i);
        if (!_isRecord(value)) {
          adoptValue(value);
        } else if (!JS<bool>('!', '#.has(#)', _seenRecords, value)) {
          JS('', '#.add(#)', _seenRecords, value);
          if (JS<bool>('!', '# === null', inner)) inner = JS('', '[]');
          JS('', '#.push(#)', inner, value);
        }
      }
    } catch (_) {
      // A proxy of a record that throws: its fields were not all seen.
      JS('', '#.delete(#)', _seenRecords, record);
    }
  }

  visit(record);
  if (!JS<bool>('!', '# === null', inner)) {
    for (var i = 0; i < JS<int>('!', '#.length', inner); ++i) {
      visit(JS('', '#[#]', inner, i));
    }
  }
  return record;
}

bool isJsInterop(obj) {
"##,
    ),
    // The class of an object without a global constructor is found at its use
    // (`Ctx::adopts_receiver`, `Ctx::adopts_result`), as in dart2js, so nothing is put in
    // `window`. Without a filter (`--no-user-prune`) nothing looks for it there.
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/runtime.dart",
        "bool polyfill(window) => ",
        r##"bool polyfill(window) {
  if (!JS_GET_FLAG('WEB_PEERS')) return _polyfill(window);
  if (JS<bool>('!', '#[#] === true', window, _polyfilled)) return false;
  JS('', '#[#] = true', window, _polyfilled);
  return true;
}

bool _polyfill(window) => "##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        "  JS('', '#.set(#, #)', _extensionMap, name, dartExtType);\n",
        r##"  JS('', '#.set(#, #)', _extensionMap, name, dartExtType);
  if (JS_GET_FLAG('HOST_VALUES')) {
    // At load: the engine compiles again what depends on a prototype that changes.
    if (JS<bool>('!', '# === "Array"', name)) _markReady();
  }
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        "/// Apply a previously registered extension for testing purposes.\n",
        r##"void _markReady() {
  try {
    JS('', 'Object.defineProperty(#.prototype, #, {value: true})',
        JS_CLASS_REF(Object), _readyProperty);
    JS('', 'Object.defineProperty(Array.prototype, #, {value: true})',
        _readyProperty);
  } catch (_) {
    // A page that froze its arrays: each of them takes the long way.
  }
}

/// [record] is the prototype of a class of records.
void _markRecord(record) {
  JS('', 'Object.defineProperty(#, #, {value: false})', record, _readyProperty);
}

/// Apply a previously registered extension for testing purposes.
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/records.dart",
        "  JS('', '#.set(#, #)', _records, shapeKey, newRecord);\n",
        r##"  if (JS_GET_FLAG('HOST_VALUES')) _markRecord(recordPrototype);
  JS('', '#.set(#, #)', _records, shapeKey, newRecord);
"##,
    ),
    // `_children` is this text, whose class its annotation already says.
    (
        HOST_OBJECTS,
        "html/dart2js/html_dart2js.dart",
        "_childElements = element._children as HtmlCollection,",
        "_childElements = JS<HtmlCollection>('!', '#.children', element),",
    ),
    (
        HOST_OBJECTS,
        "_internal/js_shared/lib/rti.dart",
        r##"import 'dart:_recipe_syntax';
"##,
        r##"import 'dart:_recipe_syntax';
import 'dart:_runtime' as host show adoptArray, functionType, knownArray;
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_shared/lib/rti.dart",
        r##"  if (_Utils.isArray(object)) return true;
"##,
        r##"  if (_Utils.isArray(object)) {
    if (JS_GET_FLAG('HOST_VALUES')) {
      // `host.knownArray` here: the call of a function with a `try` costs as much
      // as the test.
      try {
        if (JS<bool>('!', '# instanceof Array', object)) return true;
      } catch (_) {}
      host.adoptArray(object);
    }
    return true;
  }
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_shared/lib/rti.dart",
        r##"  if (_Utils.isArray(object)) {
    return _arrayInstanceType(object);
  }
"##,
        r##"  if (_Utils.isArray(object)) {
    if (JS_GET_FLAG('HOST_VALUES')) host.knownArray(object);
    return _arrayInstanceType(object);
  }
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_shared/lib/rti.dart",
        r##"  var signature = JS('', '#[#]', closure, signatureName);
"##,
        r##"  var signature = JS_GET_FLAG('HOST_VALUES')
      ? host.functionType(closure)
      : JS('', '#[#]', closure, signatureName);
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        r##"  if (JS('!', '#[#] != null', obj, _objectType)) return false;
"##,
        r##"  if (JS_GET_FLAG('HOST_VALUES')) {
    if (_jsInstanceOf(obj, Object)) return false;
    return _hostPeer(obj, _objectType) == null;
  }
  if (JS('!', '#[#] != null', obj, _objectType)) return false;
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        r##"  var constructor = JS('!', '#.constructor', obj);
"##,
        r##"  if (JS_GET_FLAG('HOST_VALUES') &&
      JS<bool>('!', 'typeof # == "object" && !(# instanceof #)', obj, obj,
          JS_CLASS_REF(Object))) {
    final classRef = _hostPeer(obj, _objectType);
    if (classRef != null) return classRef;
  }
  var constructor = JS('!', '#.constructor', obj);
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"      JS<bool>('!', '#[#] !== void 0 && !(# instanceof #)', obj,
          extensionSymbol('toString'), obj, JS_CLASS_REF(Object))) {
"##,
        r##"      (JS_GET_FLAG('HOST_VALUES') && isHostObject(obj)
          ? _hostClass(obj) != null && !_isForged(obj)
          : JS<bool>('!', '#[#] !== void 0 && !(# instanceof #)', obj,
              extensionSymbol('toString'), obj, JS_CLASS_REF(Object)))) {
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"    ? JS<bool>('!', '#[#] == null', obj, JS_GET_NAME(JsGetName.SIGNATURE_NAME))
    : JS<bool>('!', '# != null && typeof # == "object" && !(# instanceof #)',
"##,
        r##"    ? (JS_GET_FLAG('HOST_VALUES')
        ? functionType(obj) == null
        : JS<bool>(
            '!', '#[#] == null', obj, JS_GET_NAME(JsGetName.SIGNATURE_NAME)))
    : JS<bool>('!', '# != null && typeof # == "object" && !(# instanceof #)',
"##,
    ),
    // The values that are not objects, and the arrays, first, in the order of
    // dart2js (`getInterceptor$`): no property is read, and the class is a constant.
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/runtime.dart",
        r##"        JSArray,
        JSFunction,
        JSInt,
        jsNull,
        JSNumNotInt,
"##,
        r##"        JSArray,
        JSBool,
        JSFunction,
        JSInt,
        jsNull,
        JSNumNotInt,
        JSString,
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/rtti.dart",
        r##"Object getInterceptorForRti(obj) {
  var classRef;
"##,
        r##"Object getInterceptorForRti(obj) {
  if (JS<bool>('!', 'typeof # == "number"', obj)) {
    return JS<bool>('!', 'Math.floor(#) == #', obj, obj)
        ? JS<Object>('!', '#.prototype', JS_CLASS_REF(JSInt))
        : JS<Object>('!', '#.prototype', JS_CLASS_REF(JSNumNotInt));
  }
  if (JS<bool>('!', 'typeof # == "string"', obj)) {
    return JS<Object>('!', '#.prototype', JS_CLASS_REF(JSString));
  }
  if (obj == null) return JS<Object>('!', '#.prototype', JS_CLASS_REF(Null));
  if (JS<bool>('!', 'typeof # == "boolean"', obj)) {
    return JS<Object>('!', '#.prototype', JS_CLASS_REF(JSBool));
  }
  if (JS<bool>('!', 'Array.isArray(#)', obj)) {
    if (JS_GET_FLAG('HOST_VALUES')) knownArray(obj);
    return JS<Object>('!', '#.prototype', JS_CLASS_REF(JSArray));
  }
  var classRef;
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/rtti.dart",
        r##"        } else if (!JS('', '#.call(#, #)', hOP, obj, _objectType)) {
          classRef = JS('', '#[#]', obj, _objectType);
        }
        // If there is no extension type then this object must not be from Dart.
        if (JS_GET_FLAG('WEB_PEERS') && classRef == null) {
"##,
        r##"        } else if (JS_GET_FLAG('HOST_VALUES')) {
          classRef = _hostClass(obj);
        } else if (!JS('', '#.call(#, #)', hOP, obj, _objectType)) {
          classRef = JS('', '#[#]', obj, _objectType);
        }
        // If there is no extension type then this object must not be from Dart.
        if (!JS_GET_FLAG('HOST_VALUES') &&
            JS_GET_FLAG('WEB_PEERS') &&
            classRef == null) {
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/rtti.dart",
        r##"          (JS('', '#[#]', obj, _objectType) != null &&
              !JS('', '#.call(#, #)', hOP, obj, _objectType))) {
"##,
        r##"          (JS_GET_FLAG('HOST_VALUES')
              ? _hostClass(obj) != null
              : (JS('', '#[#]', obj, _objectType) != null &&
                  !JS('', '#.call(#, #)', hOP, obj, _objectType)))) {
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/rtti.dart",
        r##"      if (JS_GET_FLAG('WEB_PEERS') &&
          JS<bool>('!', '#(#) != null', _nativeClassByTag, obj)) {
        return rti.instanceType(obj);
      }
"##,
        r##"      if (!JS_GET_FLAG('HOST_VALUES') &&
          JS_GET_FLAG('WEB_PEERS') &&
          JS<bool>('!', '#(#) != null', _nativeClassByTag, obj)) {
        return rti.instanceType(obj);
      }
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/rtti.dart",
        r##"    case "function":
"##,
        r##"    case "function":
      if (JS_GET_FLAG('HOST_VALUES')) return functionType(obj) ?? TYPE_REF<JavaScriptFunction>();
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/rtti.dart",
        r##"      case 'function':
"##,
        r##"      case 'function':
        if (JS_GET_FLAG('HOST_VALUES')) {
          classRef = functionType(obj) == null
              ? JS_CLASS_REF(JavaScriptFunction)
              : JS_CLASS_REF(Function);
          break;
        }
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
        r##"    return JS('!', '#[#] == null', obj, JS_GET_NAME(JsGetName.SIGNATURE_NAME));
"##,
        r##"    return JS_GET_FLAG('HOST_VALUES')
        ? functionType(obj) == null
        : JS('!', '#[#] == null', obj, JS_GET_NAME(JsGetName.SIGNATURE_NAME));
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"    ftype = JS<rti.Rti?>('', '#[#]', f, JS_GET_NAME(JsGetName.SIGNATURE_NAME));
"##,
        r##"    ftype = JS_GET_FLAG('HOST_VALUES')
        ? JS<rti.Rti?>('', '#', functionType(f))
        : JS<rti.Rti?>('', '#[#]', f, JS_GET_NAME(JsGetName.SIGNATURE_NAME));
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"  var probe = JS('', '#[#]', x, extensionSymbol('_equals'));
"##,
        r##"  if (JS_GET_FLAG('HOST_VALUES') && !JS<bool>('!', '# instanceof #', x, JS_CLASS_REF(Object))) {
    return _hostEquals(x, y);
  }
  var probe = JS('', '#[#]', x, extensionSymbol('_equals'));
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"  var probe = JS('', '#[#]', obj, extensionSymbol('hashCode'));
"##,
        r##"  var probe = JS('', '#[#]', obj, extensionSymbol('hashCode'));
  if (JS_GET_FLAG('HOST_VALUES') && isHostObject(obj)) {
    return _hostHashCode(obj, probe);
  }
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"  if (obj == null) return 'null';
"##,
        r##"  if (obj == null) return 'null';
  if (JS_GET_FLAG('HOST_VALUES') && isHostObject(obj)) return _hostText(obj);
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"  if (obj == null) return "null";
"##,
        r##"  if (obj == null) return "null";
  if (JS_GET_FLAG('HOST_VALUES') && isHostObject(obj)) return _hostText(obj);
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"extensionSymbol(String name) => JS('', 'dartx[#]', name);
"##,
        r##"extensionSymbol(String name) => JS('', 'dartx[#]', name);

/// Whether [obj] is an array without the members of Dart, or that invents them.
bool _isForged(obj) {
  final name = extensionSymbol('toString');
  try {
    return JS<bool>('!', 'Array.isArray(#) && #[#] !== #.prototype[#]', obj, obj,
        name, JS_CLASS_REF(JSArray), name);
  } catch (_) {
    return true;
  }
}

/// Whether [x], which is not an object of a class of Dart, a number, a string, a
/// boolean or null, is equal to [y]: only a function of Dart and a few native
/// classes, such as `DomRectReadOnly`, have an `operator ==`.
bool _hostEquals(x, y) {
  if (JS<bool>('!', '# === #', x, y)) return true;
  if (JS<bool>('!', 'typeof # != "object" && typeof # != "function"', x, x)) {
    return false;
  }
  final classRef = _hostClass(x);
  if (classRef == null ||
      JS<bool>('!', '# === #', classRef, JS_CLASS_REF(JSArray)) ||
      JS<bool>('!', 'typeof # == "function"', x) &&
          (JS<bool>('!', 'typeof # != "function"', y) || functionType(y) == null)) {
    return false;
  }
  return JS<bool>('!', '#.prototype[#].call(#, #)', classRef,
      extensionSymbol('_equals'), x, y);
}

/// The text of [obj], an object or a function of JavaScript.
String _hostText(obj) {
  if (JS<bool>('!', 'Array.isArray(#)', obj)) return JSArray.foreignText(obj);
  // dart2js calls the member of JavaScript if a class of `package:js` declares it: an
  // object without it throws a `NoSuchMethodError`.
  if (JS_GET_FLAG('EXTERNAL_TO_STRING') && _hostClass(obj) == null) {
    return JS<String>('!', 'String(#.toString())', obj);
  }
  // A function may be one of Dart that JavaScript got (`toJS`).
  final classRef = JS<bool>('!', 'typeof # == "function"', obj)
      ? JS_CLASS_REF(JSFunction)
      : _hostClass(obj);
  return classRef == null
      ? JS<String>('!', 'String(#)', obj)
      : JS<String>('!', '#.prototype[#].call(#)', classRef,
          extensionSymbol('toString'), obj);
}

/// The tear-off of `toString` of [obj]: two of the same object are equal.
String Function() _hostTextTearoff(obj) {
  final tear = () => _hostText(obj);
  _bound(tear, obj, 'toString', TYPE_REF<String Function()>());
  return tear;
}

/// The same for `noSuchMethod`: no native class has one of its own.
dynamic Function(Invocation) _hostNoSuchMethodTearoff(obj) {
  final tear = (Invocation invocation) => noSuchMethod(obj, invocation);
  _bound(tear, obj, 'noSuchMethod', TYPE_REF<dynamic Function(Invocation)>());
  return tear;
}

/// Gives [tear] its [type], and what the equality of two tear-offs compares.
void _bound(tear, obj, String name, Object type) {
  JS('', '#[#] = #', tear, JS_GET_NAME(JsGetName.SIGNATURE_NAME), type);
  JS('', '#._boundObject = #', tear, obj);
  JS('', '#._boundMethod = #._boundName = #._boundMethodTarget = #', tear, tear,
      tear, name);
}

/// Whether [obj], not null, has the member [symbol] of Dart.
bool _hostHasMember(obj, symbol) {
  if (!isHostObject(obj)) return JS<bool>('!', '#[#] != null', obj, symbol);
  final classRef = _hostClass(obj);
  return classRef != null && JS<bool>('!', '#.prototype[#] != null', classRef, symbol);
}

/// The hash code of [obj], an object or a function of JavaScript, which answered
/// [probe] for the member of Dart. The answer is the one of an array or of an object
/// of the browser if the prototype has the member; a proxy answers for any name, and
/// may give another number each time.
int _hostHashCode(obj, probe) {
  final name = extensionSymbol('hashCode');
  if (JS<bool>('!', 'typeof # == "number" && # in Object(Object.getPrototypeOf(#))',
      probe, name, obj)) {
    return JS<int>('!', '#', probe);
  }
  final kept = _keptHashCode(obj);
  if (kept != null) return kept;
  final classRef = _hostClass(obj);
  return classRef == null
      ? hostIdentityHashCode(obj)
      : JS<int>('!', 'Reflect.get(#.prototype, #, #)', classRef, name, obj);
}

/// The hash code of [owner], an object of JavaScript without a class in Dart, kept in
/// it: a proxy gives the one of its target, or itself, or any other value.
class _HostHashCode {
  final owner;
  final int value;
  _HostHashCode(this.owner, this.value);
}

final _hostHashCodeKey = JS('', 'Symbol("hostHashCode")');

int? _keptHashCode(obj) {
  try {
    final kept = JS('', '#[#]', obj, _hostHashCodeKey);
    if (JS<bool>('!', '# instanceof #', kept, JS_CLASS_REF(_HostHashCode))) {
      final known = JS<_HostHashCode>('!', '#', kept);
      if (JS<bool>('!', '# === #', known.owner, obj)) return known.value;
    }
  } catch (_) {
    // A proxy that throws.
  }
  return null;
}

/// `identityHashCode` of [obj], an object or a function of JavaScript that has none
/// yet. It is kept in the object, as dart2js does with one of the browser and DDC
/// with any. One that does not keep it, because it is frozen or a proxy, has 0, as
/// every object without a class has in dart2js. So has a proxy of an object that keeps
/// its own, and the other way round: the hash code of neither changes.
int hostIdentityHashCode(obj) {
  final kept = _keptHashCode(obj);
  if (kept != null) return kept;
  final hash = JS<int>('!', '(Math.random() * 0x3fffffff) | 0');
  try {
    if (!JS<bool>('!', 'Object.isExtensible(#)', obj)) return 0;
    // A function without the members of Dart, which is of another window or has no
    // prototype, is as an object without a class: `_hostHashCode` only looks there.
    if (JS<bool>('!', 'typeof # == "function"', obj)
        ? JS<bool>('!', '# in Object(Object.getPrototypeOf(#))',
            extensionSymbol('hashCode'), obj)
        : _hostClass(obj) != null) {
      JS('', '#[#] = #', obj, identityHashCode_, hash);
      if (JS<bool>('!', '#[#] === #', obj, identityHashCode_, hash)) return hash;
      JS('', 'delete #[#]', obj, identityHashCode_);
    } else if (!JS<bool>('!', '#.call(#, #)', hOP, obj, _hostHashCodeKey)) {
      // Not enumerable: a copy of the object does not get it.
      JS('', 'Object.defineProperty(#, #, {value: #, configurable: true})', obj,
          _hostHashCodeKey, _HostHashCode(obj, hash));
      if (_keptHashCode(obj) == hash) return hash;
      JS('', 'delete #[#]', obj, _hostHashCodeKey);
    }
  } catch (_) {
    // A proxy that throws: this code is strict.
  }
  return 0;
}
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"noSuchMethod(obj, Invocation invocation) {
  if (obj == null ||
"##,
        r##"noSuchMethod(obj, Invocation invocation) {
  if (obj == null ||
      // No native class has one of its own.
      JS_GET_FLAG('HOST_VALUES') && isHostObject(obj) ||
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"  var probe = JS<Type?>('', '#[#]', obj, extensionSymbol('runtimeType'));
"##,
        r##"  if (JS_GET_FLAG('HOST_VALUES') && isHostObject(obj)) {
    final classRef = JS<bool>('!', 'typeof # == "function"', obj)
        ? JS_CLASS_REF(JSFunction)
        : _hostClass(obj) ?? JS_CLASS_REF(LegacyJavaScriptObject);
    return JS<Type>('!', 'Reflect.get(#.prototype, #, #)', classRef,
        extensionSymbol('runtimeType'), obj);
  }
  var probe = JS<Type?>('', '#[#]', obj, extensionSymbol('runtimeType'));
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"JS<bool>('!', '#[#] != null', obj, _extensionType)"##,
        r##"(JS_GET_FLAG('HOST_VALUES')
          ? !_jsInstanceOf(obj, Object) && _hostPeer(obj, _extensionType) != null
          : JS<bool>('!', '#[#] != null', obj, _extensionType))"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"dynamic Function(Invocation) noSuchMethodTearoff(obj) {
"##,
        r##"dynamic Function(Invocation) noSuchMethodTearoff(obj) {
  if (JS_GET_FLAG('HOST_VALUES') && obj != null && isHostObject(obj)) {
    return _hostNoSuchMethodTearoff(obj);
  }
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/js_array.dart",
        r##"  String toString() => ListBase.listToString(this);
"##,
        r##"  String toString() => ListBase.listToString(this);

  /// The text of [list], an array of JavaScript, which may not answer with the
  /// members of this class: its length and its elements are all that is asked, in
  /// the order of `listToString`.
  static String foreignText(list) {
    if (isToStringVisiting(list)) return '[...]';
    toStringVisiting.add(list);
    try {
      final length = JS<int>('!', '#.length', list);
      var text = '[';
      for (var i = 0;; i++) {
        if (JS<bool>('!', '#.length !== #', list, length)) {
          throw ConcurrentModificationError(list);
        }
        if (JS<bool>('!', '!(# < #)', i, length)) return '$text]';
        text = '$text${i == 0 ? '' : ', '}${JS('', '#[#]', list, i)}';
      }
    } finally {
      toStringVisiting.removeLast();
    }
  }
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/types.dart",
        r##"  return JS<bool>(
      '!', '#[#] != null', obj, JS_GET_NAME(JsGetName.SIGNATURE_NAME));
"##,
        r##"  return JS_GET_FLAG('HOST_VALUES')
      ? functionType(obj) != null
      : JS<bool>(
          '!', '#[#] != null', obj, JS_GET_NAME(JsGetName.SIGNATURE_NAME));
"##,
    ),
    // A dynamic access of a proxy that does not know the names of Dart, and answers
    // `undefined`: the member is the one of the prototype. Any other object answers it
    // itself, and only pays the test of the value.
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"    if (hasField(typeSigHolder, f) || hasGetter(typeSigHolder, f))
      return JS('', '#[#]', obj, f);
"##,
        r##"    if (hasField(typeSigHolder, f) || hasGetter(typeSigHolder, f)) {
      final value = JS('', '#[#]', obj, f);
      return JS_GET_FLAG('HOST_VALUES') &&
              JS<bool>('!', '# === void 0', value) &&
              obj != null &&
              isHostObject(obj)
          ? _hostMember(obj, f)
          : value;
    }
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"  return _checkAndCall(
      f, ftype, obj, typeArgs, args, named, displayName, defaults);
"##,
        r##"  if (JS_GET_FLAG('HOST_VALUES') &&
      JS<bool>('!', '# === void 0', f) &&
      ftype != null &&
      obj != null &&
      isHostObject(obj)) {
    f = _hostMember(obj, symbol);
  }
  return _checkAndCall(
      f, ftype, obj, typeArgs, args, named, displayName, defaults);
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/types.dart",
        r##"  return JS<bool>('!', '#.# != null', obj, rti.interfaceTypeRecipePropertyName);
"##,
        r##"  return JS_GET_FLAG('HOST_VALUES')
      ? JS<bool>('!', 'typeof #.# == "string"', obj,
          rti.interfaceTypeRecipePropertyName)
      : JS<bool>('!', '#.# != null', obj, rti.interfaceTypeRecipePropertyName);
"##,
    ),
    (
        HOST_OBJECTS,
        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
        r##"  final tear = JS<String Function()>('!', '() => String(#)', obj);
"##,
        r##"  if (JS_GET_FLAG('HOST_VALUES')) return _hostTextTearoff(obj);
  final tear = JS<String Function()>('!', '() => String(#)', obj);
"##,
    ),
];

/// The end of the file and the beginning of the text of each patch of
/// [`PATCHES`] that only the SDK 3.6.2 has: 3.14 does not have the code, or a
/// patch for what it has in its place.
const ONLY_3_6: &[(&str, &str)] = &[
    (
        "private/custom_hash_map.dart",
        "          if (equals(k, key)) {\n            V value",
    ),
    (
        "private/custom_hash_map.dart",
        "  void operator []=(K key, V value) {\n    var keyMap",
    ),
    (
        "private/custom_hash_map.dart",
        "  V putIfAbsent(K key, V ifAbsent()) {\n    var keyMap = _keyMap;\n    int hash",
    ),
    (
        "private/custom_hash_map.dart",
        "        if (equals(k, key)) {\n          if (n == 1) {\n",
    ),
    (
        "ddc_runtime/operations.dart",
        "  if (obj == null ||\n      JS<bool>('!', '#[#] !== void 0', obj, extensionSymbol(",
    ),
    ("ddc_runtime/operations.dart", "bind(obj, name, method) {\n"),
    (
        "ddc_runtime/operations.dart",
        "  var methodType = getMethodType(obj, name);\n",
    ),
    (
        "ddc_runtime/operations.dart",
        "      // they are needed for a dynamic call.\n      var defaultTypeArgs = getMethodDefaultTypeArgs(obj, name);\n",
    ),
    (
        "ddc_runtime/operations.dart",
        "/// Binds the `call` method of an interface type",
    ),
    (
        "ddc_runtime/errors.dart",
        "  throw internal.LateError(name);\n",
    ),
    (
        "lib/rti.dart",
        "  static const int kindGenericFunctionParameter = 14;\n",
    ),
    (
        "async/future_impl.dart",
        "  FutureOr<T> handleValue(S sourceResult) {\n    return _zone.runUnary<",
    ),
    (
        "private/linked_hash_map.dart",
        "      value = JS('', 'null');\n",
    ),
    (
        "ddc_runtime/operations.dart",
        "  if (!_ddcDeferredLoading) {\n    var result = ",
    ),
    (
        "ddc_runtime/operations.dart",
        "  final result = JS<bool>('!', '# !== void 0', probe)\n",
    ),
    (
        "ddc_runtime/operations.dart",
        "      : JS('', '#.toString()', obj);\n",
    ),
    (
        "ddc_runtime/operations.dart",
        "  return bind(obj, 'toString', null);\n",
    ),
    (
        "ddc_runtime/operations.dart",
        "      JS<bool>('!', '#[#] !== void 0 && !(# instanceof #)', obj,\n",
    ),
    (
        "ddc_runtime/operations.dart",
        "dynamic Function(Invocation) noSuchMethodTearoff(obj) {\n",
    ),
    (
        "ddc_runtime/operations.dart",
        "  final tear = JS<String Function()>(",
    ),
];

/// The same for the patches of [`PATCHES`] that only the SDK 3.14 has.
const ONLY_3_14: &[(&str, &str)] = &[
    (
        "private/linked_hash_map.dart",
        "    V value = ifAbsent();\n",
    ),
    (
        "ddc_runtime/operations.dart",
        "  if (JS<bool>('!', '# !== void 0', probe)) {\n    // If this",
    ),
    (
        "ddc_runtime/operations.dart",
        "  var result = JS('', '#.toString()', obj);\n",
    ),
    (
        "ddc_runtime/operations.dart",
        "  return tearoff(obj, null, 'toString');\n",
    ),
];

/// Whether `patch` is one of `list`.
fn is_listed(list: &[(&str, &str)], patch: &Patch) -> bool {
    (list.iter()).any(|(file, text)| patch.1.ends_with(file) && patch.2.starts_with(text))
}

/// The patches that begin or end inside a string of the SDK: text of JavaScript,
/// which is no code of Dart. Each line names them as in [`ONLY_3_6`].
const IN_A_STRING: &[(&str, &str)] = &[
    (
        "ddc_runtime/runtime.dart",
        "        $window.FontFaceSet = Object.getPrototypeOf(",
    ),
    ("ddc_runtime/errors.dart", "      constructor(error) {\n"),
    (
        "ddc_runtime/errors.dart",
        "'''class DartError extends Error {\n",
    ),
    ("ddc_runtime/errors.dart", "        return #(this[#]);\n"),
    (
        "ddc_runtime/errors.dart",
        "'''class RethrownDartError extends # {\n",
    ),
    ("ddc_runtime/errors.dart", "#(this[#]) + \"\\\\n\";\n"),
    (
        "ddc_runtime/operations.dart",
        "  // Tracks if these local variables have been saved",
    ),
    ("ddc_runtime/operations.dart", "  if (setter != null) {\n"),
    (
        "ddc_runtime/runtime.dart",
        "    // These settings must be configured before the application",
    ),
    (
        "ddc_runtime/runtime.dart",
        "    var globalState = (typeof window != \"undefined\") ? window",
    ),
    (
        "ddc_runtime/runtime.dart",
        "    // By default, stack traces cutoff at 10.",
    ),
    (
        "ddc_runtime/operations.dart",
        "      if ($name[0] === '_') {\n",
    ),
    ("ddc_runtime/errors.dart", "      get message() {\n"),
    (
        "ddc_runtime/operations.dart",
        "    if (init == null) return value;\n",
    ),
    (
        "ddc_runtime/operations.dart",
        "    // Must set before calling init in case it is recursive.\n",
    ),
    ("ddc_runtime/operations.dart", "    init = null;\n"),
    ("ddc_runtime/operations.dart", "      init = null;\n"),
    ("ddc_runtime/errors.dart", "          error[#] = this;\n"),
    (
        "js_dev_runtime/patch/async_patch.dart",
        "              } catch (error) {\n",
    ),
];

/// How a patch finds its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Search {
    /// It is code of Dart: in the same lines, or else in others ([`tokens`]).
    Code,
    /// Byte by byte only: a part of a string ([`IN_A_STRING`]), or code with a
    /// comment at one end, which says which place it is.
    Bytes,
    /// Byte by byte, and the SDK may not have it: it is of another version.
    OtherVersion,
}

/// The patches that an SDK of `version` takes, those of [`PATCHES`] and, from
/// 3.14 on, those written for its text, and how each finds it. One of the other
/// version is still tried, for an SDK that took the code from there.
fn patches_of(version: Option<SdkVersion>) -> impl Iterator<Item = (&'static Patch, Search)> {
    let (others, own): (_, &[Patch]) = if is_3_14(version) {
        (ONLY_3_6, v3_14::PATCHES)
    } else {
        (ONLY_3_14, &[])
    };
    let of_common = move |p| match is_listed(others, p) {
        true => (p, Search::OtherVersion),
        false => (p, search_of(p)),
    };
    (PATCHES.iter().map(of_common)).chain(own.iter().map(|p| (p, search_of(p))))
}

/// How `patch` finds its text in an SDK that has it.
fn search_of(patch: &Patch) -> Search {
    let old = patch.2.trim();
    let last = old.lines().last().unwrap_or_default();
    match is_listed(IN_A_STRING, patch) || old.starts_with("//") || last.contains("//") {
        true => Search::Bytes,
        false => Search::Code,
    }
}

/// Whether `version` has the code of SDK 3.14.
fn is_3_14(version: Option<SdkVersion>) -> bool {
    version.is_some_and(|v| v.language >= LanguageVersion::new(3, 14))
}

/// A patch of one file.
#[derive(Debug, PartialEq, Eq)]
struct Edit<'e> {
    switch: Option<&'e str>,
    old: &'e str,
    new: &'e str,
    search: Search,
}

impl Edit<'_> {
    /// What tells it from the other patches of the file, in one line: the beginning
    /// of its text, and the switch.
    fn name(&self) -> String {
        let words: Vec<&str> = self.old.split_whitespace().collect();
        let text: String = words.join(" ").chars().take(120).collect();
        match self.switch {
            Some(switch) => format!("{text} ({switch})"),
            None => text,
        }
    }
}

/// The body of `log` of `dart:developer`.
const LOG: &str = r##"  Object items =
      JS('!', '{ message: #, name: #, level: # }', message, name, level);
  if (time != null) JS('', '#.time = #', items, time);
  if (sequenceNumber != null) {
    JS('', '#.sequenceNumber = #', items, sequenceNumber);
  }
  if (zone != null) JS('', '#.zone = #', items, zone);
  if (error != null) JS('', '#.error = #', items, error);
  if (stackTrace != null) JS('', '#.stackTrace = #', items, stackTrace);

  JS('', 'console.debug("dart.developer.log", #)', items);
}"##;

/// Edits on top of [`PATCHES`] under `--legacy-browsers`: the texts of ours
/// that have syntax newer than ES2017, rewritten without it (the SDK's own
/// JavaScript has none), and what an old browser needs done otherwise.
const LEGACY_PATCHES: &[(Option<&str>, &str, &str, &str)] = &[
    (
        Some("DARTFORGE_JSPROD_POSITIONAL_TYPE_VARIABLES"),
        "_internal/js_shared/lib/rti.dart",
        "  return JS('', '#[0] === # ? \"\" + (+#[1] + 1) : #[#[0]]?.[#[1]]', parts,\n      interfaceName, parts, _Universe.findRule(universe, interfaceName), parts,\n      parts);\n",
        "  if (JS<bool>('!', '#[0] === #', parts, interfaceName)) {\n    return JS('', '\"\" + (+#[1] + 1)', parts);\n  }\n  var entry = JS('', '#[#[0]]', _Universe.findRule(universe, interfaceName), parts);\n  return JS('', '# == null ? void 0 : #[#[1]]', entry, entry, parts);\n",
    ),
    // An expression the browser refuses goes to our engine, when the file has
    // it (`regexp.rs` of the production emitter); its refusal is the
    // browser's.
    (
        None,
        "_internal/js_dev_runtime/private/regexp_helper.dart",
        "            'return new RegExp(#, # + # + # + # + #);'\n            '} catch (e) {'\n            'return e;'\n            '}'\n            '})()',\n        source,\n        m,\n        i,\n        u,\n        s,\n        g);\n",
        "            'return new RegExp(#, # + # + # + # + #);'\n            '} catch (e) {'\n            'try {'\n            'return dartforgeRegExp(#, # + # + # + # + #);'\n            '} catch (_) {'\n            'return e;'\n            '}'\n            '}'\n            '})()',\n        source,\n        m,\n        i,\n        u,\n        s,\n        g,\n        source,\n        m,\n        i,\n        u,\n        s,\n        g);\n",
    ),
];

/// The libraries whose native classes extend `NativeWebObject` in production,
/// and not `JavaScriptObject`: every mention of the second in them is the import
/// or an `extends`.
const WEB_LIBRARIES: &[&str] = &[
    "html/dart2js/html_dart2js.dart",
    "indexed_db/dart2js/indexed_db_dart2js.dart",
    "svg/dart2js/svg_dart2js.dart",
    "web_audio/dart2js/web_audio_dart2js.dart",
    "web_gl/dart2js/web_gl_dart2js.dart",
];

/// `(from, to)` of [`WEB_LIBRARIES`].
const WEB_SUPERCLASS: (&str, &str) = ("JavaScriptObject", "NativeWebObject");

/// The switch of the texts of native objects.
const NATIVE_TEXT: Option<&str> = Some("DARTFORGE_JSPROD_NATIVE_TEXT");

/// The switch of the type and the texts of JavaScript objects.
const FOREIGN_TEXT: Option<&str> = Some("DARTFORGE_JSPROD_FOREIGN_TEXT");

/// The switch of the errors and the objects of primitives of JavaScript.
const JS_VALUES: Option<&str> = Some("DARTFORGE_JSPROD_JS_VALUES");

/// The switch of the members of what is not an object of Dart.
const HOST_OBJECTS: Option<&str> = Some("DARTFORGE_JSPROD_HOST_OBJECTS");

/// The switch of the runtime type of a list.
const LIST_TYPE: Option<&str> = Some("DARTFORGE_JSPROD_LIST_TYPE");

/// Whether the patches of `DARTFORGE_JSPROD_HOST_OBJECTS` are applied. Others use
/// their functions, behind `JS_GET_FLAG('HOST_VALUES')`, which is `false` without them.
pub fn host_objects() -> bool {
    [
        dartforge_elements::env_switch!("DARTFORGE_JSPROD_SDK_PATCHES"),
        dartforge_elements::env_switch!("DARTFORGE_JSPROD_HOST_OBJECTS"),
    ]
    .iter()
    .all(|v| v.is_none_or(|v| v != "0"))
}

/// Whether the patch of `switch` is left out: the switch set to `0`. The
/// `JSArray` patches are also left out under the experimental fresh-list
/// append (`crate::fresh_list_append`), whose helper reproduces the original
/// `add` (`checkGrowable`, then `push`) and certifies that source.
fn switched_off(switch: Option<&str>) -> bool {
    let Some(name) = switch else {
        return false;
    };
    if std::env::var(name).is_ok_and(|v| v == "0") {
        return true;
    }
    name == "DARTFORGE_JSPROD_ARRAY_PATCHES"
        && [
            "DARTFORGE_JSPROD_FRESH_LIST_APPEND",
            "DARTFORGE_JSPROD_FRESH_LIST_APPEND_CLOSED",
        ]
        .iter()
        .any(|v| std::env::var(v).is_ok_and(|v| v == "1"))
}

/// Applies `PATCHES` to `sdk` as overlay replacements. The patched files
/// are written once, by content, under `dir`. With `legacy_browsers`, also
/// `LEGACY_PATCHES`. A patch that is not applied is a warning, unless it is of
/// another version.
///
/// # Errors
///
/// A corrected file that cannot be written: without it the program would be compiled
/// with the SDK as it is, and be wrong.
pub fn apply(sdk: &mut SdkLayout, dir: &Path, legacy_browsers: bool) -> Result<(), String> {
    let mut by_file: Vec<(&str, Vec<Edit>)> = Vec::new();
    let legacy = if legacy_browsers { LEGACY_PATCHES } else { &[] };
    let legacy = legacy.iter().map(|p| (p, search_of(p)));
    for (&(switch, file, old, new), search) in patches_of(sdk.version).chain(legacy) {
        if switched_off(switch) {
            continue;
        }
        let edit = Edit {
            switch,
            old,
            new,
            search,
        };
        match by_file.iter_mut().find(|(f, _)| *f == file) {
            Some((_, v)) => v.push(edit),
            None => by_file.push((file, vec![edit])),
        }
    }
    let mut patched = Vec::new();
    for (file, edits) in by_file {
        let original = normalize(&sdk.root.join(file));
        if sdk.replacements.contains_key(&original) {
            continue;
        }
        let text = match std::fs::read_to_string(&original) {
            Ok(text) => text,
            Err(e) => {
                eprintln!(
                    "warning: {}: {e}: the corrections of this file were not made",
                    original.display()
                );
                continue;
            }
        };
        let (text, missed) = apply_edits(&text, &edits);
        for edit in missed {
            eprintln!(
                "warning: {file} of this SDK does not have once the text of a correction: {}",
                edit.name()
            );
        }
        let Some(text) = text else {
            continue;
        };
        let path = write_by_content(dir, file, &text).ok_or_else(|| {
            let dir = dir.display();
            format!("{file}: the corrections cannot be written in {dir}: set DARTFORGE_CACHE_DIR")
        })?;
        patched.push(original.clone());
        sdk.replacements.insert(original, path);
    }
    if switched_off(NATIVE_TEXT) {
        return Ok(());
    }
    // The superclass exists only in a patched `interceptors.dart`.
    let interceptors =
        normalize(&(sdk.root).join("_internal/js_dev_runtime/private/interceptors.dart"));
    let source = sdk.replacements.get(&interceptors).unwrap_or(&interceptors);
    let has_superclass = match std::fs::read_to_string(source) {
        Ok(text) => text.contains(&format!("class {} extends", WEB_SUPERCLASS.1)),
        Err(e) => {
            eprintln!(
                "warning: {}: {e}: the browser's classes were not corrected",
                source.display()
            );
            return Ok(());
        }
    };
    // The correction that declares it was named above.
    if !has_superclass {
        return Ok(());
    }
    let mut without = Vec::new();
    for file in WEB_LIBRARIES {
        let original = normalize(&sdk.root.join(file));
        // A library with patches of its own gets the superclass as well.
        let source = match sdk.replacements.get(&original) {
            Some(path) if patched.contains(&original) => path,
            Some(_) => continue,
            None => &original,
        };
        let text = match std::fs::read_to_string(source) {
            Ok(text) => text,
            Err(e) => {
                eprintln!(
                    "warning: {}: {e}: the corrections of this file were not made",
                    source.display()
                );
                continue;
            }
        };
        if !text.contains(WEB_SUPERCLASS.0) {
            without.push(*file);
            continue;
        }
        let text = text.replace(WEB_SUPERCLASS.0, WEB_SUPERCLASS.1);
        let path = write_by_content(dir, file, &text).ok_or_else(|| {
            let dir = dir.display();
            format!("{file}: the corrections cannot be written in {dir}: set DARTFORGE_CACHE_DIR")
        })?;
        sdk.replacements.insert(original, path);
    }
    if !without.is_empty() {
        eprintln!(
            "warning: {} of this SDK does not have the text of a correction: {}",
            without.join(", "),
            WEB_SUPERCLASS.0
        );
    }
    Ok(())
}

/// Recover the canonical source only for a byte-exact current compiler overlay.
/// The caller must still verify the recovered canonical source's identity.
pub(crate) fn original_if_current_patch(file: &str, selected: &str) -> Option<String> {
    if std::env::var("DARTFORGE_JSPROD_SDK_PATCHES").is_ok_and(|v| v == "0") {
        return None;
    }
    let web = WEB_LIBRARIES.contains(&file) && !switched_off(NATIVE_TEXT);
    let mut without_superclass = selected.to_owned();
    if web {
        let (from, to) = WEB_SUPERCLASS;
        without_superclass = selected.replace(to, from);
        if without_superclass.replace(from, to) != selected {
            return None;
        }
    }
    let edits: Vec<_> = PATCHES
        .iter()
        .filter(|(switch, path, _, _)| *path == file && !switched_off(*switch))
        .map(|(_, _, old, new)| (*old, *new))
        .collect();
    if web && edits.is_empty() {
        return Some(without_superclass);
    }
    reverse_and_roundtrip(&without_superclass, &edits)
}

fn reverse_and_roundtrip(selected: &str, edits: &[(&str, &str)]) -> Option<String> {
    let mut canonical = selected.to_owned();
    let crlf = selected.contains("\r\n");
    for &(old, new) in edits.iter().rev() {
        let (old, new) = if crlf {
            (old.replace('\n', "\r\n"), new.replace('\n', "\r\n"))
        } else {
            (old.to_owned(), new.to_owned())
        };
        if canonical.matches(&new).count() == 1 {
            canonical = canonical.replacen(&new, &old, 1);
        }
    }
    let exact = |&(old, new): &(_, _)| Edit {
        switch: None,
        old,
        new,
        search: Search::OtherVersion,
    };
    let edits: Vec<_> = edits.iter().map(exact).collect();
    (apply_edits(&canonical, &edits).0?.as_str() == selected).then_some(canonical)
}

/// `source` with the edits, in order, or `None` if it is the same, and the edits
/// whose text it does not have once, unless they are of another version. A text of
/// code that is not there byte by byte is looked for by its tokens
/// ([`tokens::places`]), and not taken for the one statement after an `if`; the
/// white space and the comments around it stay.
fn apply_edits<'a, 'e>(source: &str, edits: &'a [Edit<'e>]) -> (Option<String>, Vec<&'a Edit<'e>>) {
    let crlf = source.contains("\r\n");
    let mut text = source.to_owned();
    let mut changed = false;
    let mut missed = Vec::new();
    for edit in edits {
        let lines = |t: &str| match crlf {
            true => t.replace('\n', "\r\n"),
            false => t.to_owned(),
        };
        let (old, new) = (lines(edit.old), lines(edit.new));
        let by_tokens = match (text.matches(&old).count(), edit.search) {
            (1, _) => {
                text = text.replacen(&old, &new, 1);
                changed = true;
                continue;
            }
            (0, Search::Code) => tokens::places(&text, edit.old).unwrap_or_default(),
            _ => Vec::new(),
        };
        let [
            tokens::Place {
                range,
                is_body: false,
            },
        ] = &by_tokens[..]
        else {
            if edit.search != Search::OtherVersion {
                missed.push(edit);
            }
            continue;
        };
        // A comment at the end of `new` does not take the rest of the line.
        let rest = text[range.end..].lines().next().unwrap_or_default();
        let comment = (new.trim().lines().last()).is_some_and(|l| l.contains("//"));
        let end = match comment && !rest.trim().is_empty() {
            true => lines("\n"),
            false => String::new(),
        };
        text.replace_range(range.clone(), &format!("{}{end}", new.trim()));
        changed = true;
    }
    (changed.then_some(text), missed)
}

/// Resolves `.` and `..` lexically, like the key of the overlay
/// (`SdkLayout::replacement`).
fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::PATCHES;

    /// Every patch of the SDK at `lib`, in order, finds its text in one place, the
    /// ones of the other version find none, and only those of `IN_OTHER_LINES` find
    /// it by its tokens. The files are read with the line ends `\n` and `\r\n`, and
    /// what comes out has no error of syntax in the language of the SDK.
    fn check_the_patches(lib: &std::path::Path, version: super::SdkVersion) {
        use super::Search;
        use super::tokens::{is_in_code, is_in_string, places};
        let features = dartforge_frontend::features::LibraryFeatures::new(version.language, &[]);
        let is_3_14 = super::is_3_14(Some(version));
        let in_lines = |t: &str, crlf| match crlf {
            true => t.replace('\n', "\r\n"),
            false => t.to_owned(),
        };
        for crlf in [false, true] {
            let read = |file: &str| {
                let text = std::fs::read_to_string(lib.join(file)).unwrap();
                in_lines(&text.replace("\r\n", "\n"), crlf)
            };
            let mut texts: std::collections::BTreeMap<&str, String> = Default::default();
            let mut in_other_lines = Vec::new();
            let legacy = (super::LEGACY_PATCHES.iter()).map(|p| (p, super::search_of(p)));
            for (patch, search) in super::patches_of(Some(version)).chain(legacy) {
                let &(switch, file, old, new) = patch;
                let text = texts.entry(file).or_insert_with(|| read(file));
                let by_tokens = places(text, old);
                let bytes = in_lines(old, crlf);
                let exact: Vec<usize> = text.match_indices(&bytes).map(|(at, _)| at).collect();
                let right = match (search, &exact[..], by_tokens.as_deref()) {
                    (Search::OtherVersion, [], None | Some([])) => true,
                    // The same place in any form.
                    (Search::Code, &[at], Some([p])) => {
                        at <= p.range.start && p.range.end <= at + bytes.len()
                    }
                    (Search::Code, [], Some([_])) => {
                        in_other_lines.push(old.trim().lines().next().unwrap());
                        true
                    }
                    (Search::Bytes, &[at], None | Some([])) => {
                        let in_string = super::is_listed(super::IN_A_STRING, patch);
                        let start = at + bytes.len() - bytes.trim_start().len();
                        let end = at + bytes.trim_end().len();
                        (is_in_string(text, start) || is_in_string(text, end)) == in_string
                            && (in_string || is_in_code(text, start))
                    }
                    _ => false,
                };
                assert!(right, "{file}, {search:?}, {exact:?}, {by_tokens:?}: {old}");
                if search == Search::OtherVersion {
                    continue;
                }
                let edits = [super::Edit {
                    switch,
                    old,
                    new,
                    search,
                }];
                let (changed, missed) = super::apply_edits(text, &edits);
                assert!(missed.is_empty(), "{file}: {old}");
                let changed = changed.unwrap();
                *text = changed;
            }
            let expected: &[&str] = if is_3_14 { IN_OTHER_LINES } else { &[] };
            assert_eq!(in_other_lines, expected);
            for file in super::WEB_LIBRARIES {
                let text = texts.entry(*file).or_insert_with(|| read(file));
                assert!(text.contains(super::WEB_SUPERCLASS.0), "{file}");
                *text = text.replace(super::WEB_SUPERCLASS.0, super::WEB_SUPERCLASS.1);
            }
            let mut interner = dartforge_intern::Interner::new();
            for (file, text) in texts {
                let parsed = dartforge_frontend::parser::parse_with(&text, &mut interner, features);
                assert!(
                    parsed.diagnostics.is_empty(),
                    "{file}: {:?}",
                    parsed.diagnostics
                );
            }
        }
    }

    /// The first line of each patch of [`PATCHES`] that the SDK 3.14.5 has in other
    /// lines, in the order they are made.
    const IN_OTHER_LINES: &[&str] = &[
        "typeArguments: JS('!', '# || []', typeArgs),",
        "Object items =",
        "JS<bool>('!', '#.hasOwnProperty(#) || #.hasOwnProperty(#)',",
        "error) &&",
        "error) &&",
        "trackCall(obj) {",
        "return Map.unmodifiable(Map.fromIterable(getOwnPropertyNames(namedArgs),",
        "if (JS('!', '# === #.Object', jsType, global_)) {",
        "_installProperties(",
        "switch (Rti._getKind(base)) {",
        "for (var i = 0; i < typeParameterCount; i++) {",
        "if (setterType != null) {",
        "_Utils.asRti(_Utils.arrayAt(named, i + 2)), genericContext) +",
        "String _functionRtiToString(Rti functionType, List<String>? genericContext,",
        "void _awaitOnObject(Object? object, _WrappedAsyncBody bodyFunction) {",
        "function,",
        "if (compare == null) {",
        "var result =",
        "final class NativeByteBuffer extends JavaScriptObject implements ByteBuffer {",
        "if (trace.isEmpty || _jsObjectMissingTrace != null) {",
        "return JS<bool>(",
        "'return new RegExp(#, # + # + # + # + #);'",
    ];

    /// The version of the SDK at `lib`.
    fn version_of(lib: &std::path::Path) -> super::SdkVersion {
        let version = dartforge_elements::sdk_discovery::sdk_version(lib).unwrap();
        super::SdkVersion::parse(&version).unwrap()
    }

    #[test]
    fn every_patch_finds_its_text_in_the_installed_sdk() {
        let Some(lib) = dartforge_elements::sdk::SdkLayout::discover() else {
            eprintln!("no SDK; test skipped");
            return;
        };
        check_the_patches(&lib, version_of(&lib));
    }

    /// The same in the SDK of `DARTFORGE_SDK_LIB_3_14`.
    #[test]
    fn every_patch_finds_its_text_in_3_14() {
        let Some(lib) = std::env::var_os("DARTFORGE_SDK_LIB_3_14") else {
            eprintln!("DARTFORGE_SDK_LIB_3_14 not set; test skipped");
            return;
        };
        let lib = std::path::Path::new(&lib);
        let version = version_of(lib);
        assert!(super::is_3_14(Some(version)), "{}", lib.display());
        check_the_patches(lib, version);
    }

    /// Each line of the lists names one patch, and a warning does too.
    #[test]
    fn the_lists_and_the_warnings_name_one_patch_each() {
        let of_one_version = super::ONLY_3_6.iter().chain(super::ONLY_3_14);
        for line in of_one_version.chain(super::IN_A_STRING) {
            let all = (PATCHES.iter())
                .chain(super::v3_14::PATCHES)
                .chain(super::LEGACY_PATCHES);
            let named = all.filter(|p| super::is_listed(&[*line], p));
            assert_eq!(named.count(), 1, "{line:?}");
        }
        for own in [&[][..], super::v3_14::PATCHES] {
            let mut names = std::collections::BTreeSet::new();
            for &(switch, file, old, new) in PATCHES.iter().chain(own).chain(super::LEGACY_PATCHES)
            {
                let search = super::Search::Code;
                let edit = super::Edit {
                    switch,
                    old,
                    new,
                    search,
                };
                assert!(names.insert((file, edit.name())), "{file}: {}", edit.name());
            }
        }
    }

    #[test]
    fn a_patch_finds_its_text_in_other_lines_and_says_when_it_does_not() {
        use super::Search::{Bytes, Code, OtherVersion};
        let edit = |old, new, search| super::Edit {
            switch: None,
            old,
            new,
            search,
        };
        let edits = [
            edit("  f(a, b);\n", "  g(a,\n    b);\n", Code),
            edit("h();", "i();", Code),
            edit("j();", "// gone\n", Code),
            edit("k(\n);", "l();", OtherVersion),
            edit("n(\n);", "o();", Bytes),
        ];
        let apply = |source: &str| {
            let (text, missed) = super::apply_edits(source, &edits[..4]);
            (text.unwrap_or_default(), missed)
        };
        let done = |text: &str| (text.to_string(), vec![]);
        assert_eq!(
            apply("  f(a, b);\n  h(); j();"),
            done("  g(a,\n    b);\n  i(); // gone\n")
        );
        assert_eq!(
            apply("    f(\n      a,\n      b,\n    );\n  h();\n  j( );\n"),
            done("    g(a,\n    b);\n  i();\n  // gone\n")
        );
        // What comes after in the same line stays.
        assert_eq!(
            apply("  f(a,\r\n    b);\r\n  h(); j( ); m();\r\n"),
            done("  g(a,\r\n    b);\r\n  i(); // gone\r\n m();\r\n")
        );
        assert_eq!(
            apply("h(); f(a, c); j();"),
            ("i(); f(a, c); // gone\n".into(), vec![&edits[0]])
        );
        // Two places: neither is taken.
        assert_eq!(
            apply("f(a, b,); f(a,b); h(); j();"),
            ("f(a, b,); f(a,b); i(); // gone\n".into(), vec![&edits[0]])
        );
        // The patch of another version: only byte by byte, and it may be absent.
        assert_eq!(super::apply_edits("k();", &edits[3..4]), (None, vec![]));
        assert_eq!(
            super::apply_edits("k(\n);", &edits[3..4]).0.as_deref(),
            Some("l();")
        );
        // The one statement after an `if` or an `else` is not taken for another.
        for text in ["if (a) f(a, b,);", "if (a) {} else f(a, b,);"] {
            assert_eq!(
                super::apply_edits(text, &edits[..1]),
                (None, vec![&edits[0]])
            );
        }
        // Inside a string: only byte by byte, and it is missed.
        assert_eq!(
            super::apply_edits("n();", &edits[4..]),
            (None, vec![&edits[4]])
        );
        assert_eq!(
            super::apply_edits("'n(\n);'", &edits[4..]).0.as_deref(),
            Some("'o();'")
        );
    }

    #[test]
    fn inverse_requires_complete_exact_roundtrip() {
        let edits = [
            ("first-original", "first-patched"),
            ("second-original", "second-patched"),
        ];
        let original = "first-original; second-original";
        let selected = "first-patched; second-patched".to_string();
        assert_eq!(
            super::reverse_and_roundtrip(&selected, &edits).as_deref(),
            Some(original)
        );
        assert!(super::reverse_and_roundtrip("first-patched; second-original", &edits).is_none());
        assert!(super::reverse_and_roundtrip("first-original; second-patched", &edits).is_none());
        assert!(super::reverse_and_roundtrip(original, &edits).is_none());
        let mutated = format!("{selected}; unexpected-mutation");
        assert_ne!(
            super::reverse_and_roundtrip(&mutated, &edits).as_deref(),
            Some(original)
        );
    }

    /// The superclass of the browser's classes and the patches of one of these
    /// libraries add up, whichever file has both.
    #[test]
    fn the_web_libraries_get_their_superclass_and_their_patches() {
        let Some(lib) = dartforge_elements::sdk::SdkLayout::discover() else {
            return;
        };
        let mut sdk = dartforge_elements::sdk::SdkLayout::load(&lib, "dartdevc").unwrap();
        let dir = tempfile::tempdir().unwrap();
        super::apply(&mut sdk, dir.path(), false).unwrap();
        for file in super::WEB_LIBRARIES {
            let original = super::normalize(&sdk.root.join(file));
            let text = std::fs::read_to_string(&sdk.replacements[&original]).unwrap();
            assert!(!text.contains(super::WEB_SUPERCLASS.0), "{file}");
            assert!(text.contains(super::WEB_SUPERCLASS.1), "{file}");
            let canonical = std::fs::read_to_string(&original).unwrap();
            for (_, _, old, new) in PATCHES.iter().filter(|p| p.1 == *file) {
                let crlf = canonical.contains("\r\n");
                let in_file = |t: &str| {
                    if crlf {
                        t.replace('\n', "\r\n")
                    } else {
                        t.to_owned()
                    }
                };
                assert_eq!(canonical.matches(&in_file(old)).count(), 1, "{file}: {old}");
                assert!(text.contains(&in_file(new)), "{file}: {new}");
            }
            let recovered = super::original_if_current_patch(file, &text);
            assert!(recovered.as_deref() == Some(canonical.as_str()), "{file}");
        }
    }

    #[test]
    fn every_patch_changes_its_text() {
        for (_, file, old, new) in PATCHES.iter().chain(super::v3_14::PATCHES) {
            assert_ne!(old, new, "{file}");
            assert!(!old.is_empty(), "{file}");
        }
    }
}
