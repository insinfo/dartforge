//! The patches of `PATCHES` whose text is another one in SDK 3.14, in the same
//! format and with the same switches: the reason of each is there. What only
//! exists here is what 3.14 changed in the runtime under the emitter: the
//! method tear-offs.

use super::Patch;

const OPERATIONS: &str = "_internal/js_dev_runtime/private/ddc_runtime/operations.dart";
const ERRORS: &str = "_internal/js_dev_runtime/private/ddc_runtime/errors.dart";
const CLASSES: &str = "_internal/js_dev_runtime/private/ddc_runtime/classes.dart";
const INTERCEPTORS: &str = "_internal/js_dev_runtime/private/interceptors.dart";
const RTI: &str = "_internal/js_shared/lib/rti.dart";

pub(super) const PATCHES: &[Patch] = &[
    // The tear-offs. 3.14 resolves the member at each call, for the hot reload:
    // a closure with a rest parameter and four accessors defined on it. A
    // production program does not reload, so a tear-off is what it was in 3.6.2
    // and what the emitter calls: `bind`, the method bound to its object, with
    // the type of the method (`tbind` when the emitter already knows it).
    (
        None,
        OPERATIONS,
        r#"@notNull
Object tearoff(
  Object? context,
  Object? immediateMethodTargetOrLabel,
  @notNull Object property,
) {
"#,
        r#"@notNull
Object tearoff(Object? context, Object? target, @notNull Object property) {
  if (context == null) context = jsNull;
  return bind(context, _canonicalMember(context, property), null);
}

/// The tear-off of the method `name` of `obj`, or of `method`, when given, bound
/// to `obj` (`super.name`).
bind(obj, name, method, [providedType]) {
  if (obj == null) obj = jsNull;
  if (method == null) method = JS('', '#[#]', obj, name);
  var f = JS('', '#.bind(#)', method, obj);
  JS('', '#._boundObject = #', f, obj);
  JS('', '#._boundMethod = #', f, method);
  var methodType = providedType ?? getMethodType(obj, name);
  // Native JavaScript methods do not have Dart signatures attached that need
  // to be copied.
  if (methodType != null) {
    if (rti.isGenericFunctionType(methodType)) {
      // Attach the default type argument values to the new function in case
      // they are needed for a dynamic call.
      var defaultTypeArgs = getMethodDefaultTypeArgs(obj, name);
      JS('', '#._defaultTypeArgs = #', f, defaultTypeArgs);
    }
    JS('', '#[#] = #', f, JS_GET_NAME(JsGetName.SIGNATURE_NAME), methodType);
  }
  return f;
}

/// The tear-off of the method `name` of `obj`, of type `type`.
tbind(obj, name, type) => bind(obj, name, null, type);

/// Binds the `call` method of an interface type, handling null.
bindCall(obj, name) {
  if (obj == null) return null;
  var ftype = getMethodType(obj, name);
  if (ftype == null) return null;
  return bind(obj, name, null, ftype);
}

/// The tear-off of 3.14, which nothing calls.
@notNull
Object _lateTearoff(
  Object? context,
  Object? immediateMethodTargetOrLabel,
  @notNull Object property,
) {
"#,
    ),
    (
        None,
        OPERATIONS,
        "        JS<bool>('', '#._boundObject[#._boundName] == null', f, f)) {\n",
        "        JS<bool>('!', '#._boundMethod == null', f)) {\n",
    ),
    // The same for the tear-off of `toString` of an object of JavaScript, which
    // another patch wrote.
    (
        super::JS_VALUES,
        OPERATIONS,
        r#"  JS('', '#._boundName = "toString"', tear);
  JS('', '#._boundMethodTarget = "toString"', tear);
"#,
        r#"  JS('', '#._boundMethod = "toString"', tear);
"#,
    ),
    // Two tear-offs are equal with the same object and the same method, which
    // the `bind` above keeps.
    (
        None,
        INTERCEPTORS,
        r#"      '# === #._boundObject '
          '&& #._boundName === #._boundName '
          '&& #._boundMethodTarget === #._boundMethodTarget',
      boundObj,
      otherFn,
      originalFn,
      otherFn,
      originalFn,
      otherFn,
    );"#,
        r#"      '# === #._boundObject && #._boundMethod === #._boundMethod',
      boundObj,
      otherFn,
      originalFn,
      otherFn,
    );"#,
    ),
    (
        None,
        INTERCEPTORS,
        r#"    var boundName = JS<Object>('!', '#._boundName', this);
    var boundMethodTarget = JS<Object>('!', '#._boundMethodTarget', this);
    int hash = (17 * 31 + identityHashCode(boundName)) & 0x1fffffff;
    hash = (hash * 31 + identityHashCode(boundMethodTarget)) & 0x1fffffff;
    if (!JS<bool>('!', '#._isStaticTearoff', this)) {
      hash = (hash * 31 + boundObj.hashCode) & 0x1fffffff;
    }
    return hash;
"#,
        r#"    var boundMethod = JS<Object>('!', '#._boundMethod', this);
    int hash = (17 * 31 + boundObj.hashCode) & 0x1fffffff;
    return (hash * 31 + identityHashCode(boundMethod)) & 0x1fffffff;
"#,
    ),
    // What the DDC emits for this `external` outside its library bundles
    // (`compiler.dart`, `visitStaticInvocation`).
    (
        None,
        "_internal/js_dev_runtime/private/ddc_runtime/runtime.dart",
        "external int hotRestartGeneration();\n",
        "int hotRestartGeneration() => hotRestartIteration;\n",
    ),
    // The class of each method, by which the tear-offs of 3.14 are compared: the
    // emitter does not give it, neither for a class nor for a mixin application.
    (
        None,
        CLASSES,
        r#"void applyMixin(
  @notNull Object to,
  @notNull Object from,
  @notNull String mixinMethodTargetLabel,
) {
"#,
        "void applyMixin(@notNull Object to, @notNull Object from) {\n",
    ),
    (
        None,
        CLASSES,
        "  _copyMixinMethodsImmediateTargetSignature(to, from, mixinMethodTargetLabel);\n",
        "",
    ),
    (
        None,
        CLASSES,
        r#"  JS(
    '',
    '#[#] = #[#]',
    jsType,
    _methodsImmediateTargetSig,
    dartExtType,
    _methodsImmediateTargetSig,
  );
"#,
        "",
    ),
    (
        Some("DARTFORGE_JSPROD_TOSTRING_FORWARDER"),
        OPERATIONS,
        r#"  if (JS<bool>('!', '#[#] !== void 0', obj, extensionSymbol('toString'))) {
    // The bind helper can handle finding the toString method for null or Dart
"#,
        r#"  if (JS<bool>('!', '#[#] !== void 0 && !(# instanceof #)', obj,
      extensionSymbol('toString'), obj, JS_CLASS_REF(Object))) {
    // Production: a Dart object binds its JavaScript `toString`.
    // The bind helper can handle finding the toString method for null or Dart
"#,
    ),
    (
        Some("DARTFORGE_JSPROD_GBIND_PATCH"),
        OPERATIONS,
        r#"  var result = JS(
    '',
    '(...args) => #.apply(null, #.concat(args))',
    f,
    typeArgs,
  );"#,
        r#"  var result = JS<bool>('!', '#.length === 1', typeArgs)
      ? JS('', '((g, t) => function(a, b) { switch (arguments.length) { case 1: return g(t, a); case 2: return g(t, a, b); case 0: return g(t); default: return g.apply(null, [t, ...arguments]); } })(#, #[0])', f, typeArgs)
      : JS('', '(...args) => #.apply(null, #.concat(args))', f, typeArgs);"#,
    ),
    (
        None,
        OPERATIONS,
        r#"        '#.hasOwnProperty(#) || #.hasOwnProperty(#)',
        requiredNamed,
        name,
        optionalNamed,
        name,
"#,
        r#"        '# in # || # in #',
        name,
        requiredNamed,
        name,
        optionalNamed,
"#,
    ),
    (
        None,
        OPERATIONS,
        "            (name) => !JS<bool>('!', '#.hasOwnProperty(#)', namedActuals, name),\n",
        "            (name) => !JS<bool>('!', 'Object.prototype.hasOwnProperty.call(#, #)', namedActuals, name),\n",
    ),
    (
        None,
        OPERATIONS,
        "    // Check the provided type arguments against the instantiated bounds.\n    for (var i = 0; i < typeParameterCount; i++) {\n",
        "    // Check the provided type arguments against the instantiated bounds.\n    if (!JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')) for (var i = 0; i < typeParameterCount; i++) {\n",
    ),
    (
        None,
        OPERATIONS,
        "    if (setterType != null) {\n      return JS(\n",
        "    if (setterType != null) {\n      if (JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')) {\n        return JS('', '#[#] = #', obj, f, value);\n      }\n      return JS(\n",
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        OPERATIONS,
        r#"    return Map.unmodifiable(
      Map.fromIterable(
        getOwnPropertyNames(namedArgs),
        key: _dartSymbol,
        value: (k) => JS('', '#[#]', namedArgs, k),
      ),
    );
"#,
        r#"    var map = <Symbol, dynamic>{};
    for (var k in getOwnPropertyNames(namedArgs)) {
      map[_dartSymbol(k)] = JS('', '#[#]', namedArgs, k);
    }
    return UnmodifiableMapView<Symbol, dynamic>(map);
"#,
    ),
    // The parts of a program are loaded by our bundle (`$__dfLoad`).
    (
        None,
        OPERATIONS,
        r#"    var result = JS('', '#.get(#)', deferredImports, libraryUri);
    if (JS<bool>('!', '# === void 0', result)) {
      JS('', '#.set(#, # = new Set())', deferredImports, libraryUri, result);
    }
    JS('', '#.add(#)', result, importPrefix);
    // Passing"#,
        r#"    void markLoaded() {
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
    // Passing"#,
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        ERRORS,
        "      message.contains('call stack')) {",
        "      JS<bool>('!', '#.includes(#)', message, 'call stack')) {",
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        ERRORS,
        "      message.contains('too much recursion')) {",
        "      JS<bool>('!', '#.includes(#)', message, 'too much recursion')) {",
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        "_internal/js_dev_runtime/private/profile.dart",
        "trackCall(obj) {\n  if (JS<bool>('!', '!#', _trackProfile)) return;\n",
        "trackCall(obj) {}\n\n_sampledCall(obj) {\n",
    ),
    (
        Some("DARTFORGE_JSPROD_FLOOR_PATCHES"),
        CLASSES,
        r#"  if (JS('!', '# === #.Object', jsType, global_)) {
    var extName = JS<String>('!', '#.name', dartExtType);
    _warn(
      "Attempting to install properties from non-Object type '$extName' onto the native JS Object.",
    );
    return;
  }
"#,
        "  // Production: `_ontoObject` checks the JavaScript `Object` in the callers\n  // that can pass it.\n",
    ),
    (
        Some("DARTFORGE_JSPROD_FAST_PROTOTYPES"),
        CLASSES,
        r#"  _installProperties(
    jsProto,
    dartExtType,
    JS('', '#[#]', jsProto, _extensionType),
  );
"#,
        r#"  // Production: collected first, so that each member is defined once on
  // `jsProto` (a redefinition makes V8 turn the prototype into a dictionary).
  var staged = JS<Object>('!', 'Object.create(null)');
  _installProperties(
      staged, dartExtType, JS('', '#[#]', jsProto, _extensionType));
  copyTheseProperties(jsProto, staged, getOwnPropertySymbols(staged));
"#,
    ),
    (
        None,
        RTI,
        "  static const int kindGenericFunctionParameter = 13;\n",
        r#"  static const int kindGenericFunctionParameter = 13;
  static const int kindFunctionTarget = kindFunction;
  static const int kindGenericFunctionTarget = kindGenericFunction;
  static const int kindGenericFunctionHead = kindFunction;
"#,
    ),
    (
        Some("DARTFORGE_JSPROD_GENERIC_FUNCTIONS_GATE"),
        RTI,
        r#"      switch (Rti._getKind(base)) {
        case Rti.kindFunction:
          push(
            stack,
            _Universe._lookupGenericFunctionRti("#,
        r#"      switch (Rti._getKind(base)) {
        case Rti.kindGenericFunctionHead:
          push(
            stack,
            _Universe._lookupGenericFunctionRti("#,
    ),
    (
        None,
        RTI,
        r#"            _Utils.asRti(_Utils.arrayAt(named, i + 2)),
            genericContext,
          ) +
          ' ' +
          _Utils.asString(_Utils.arrayAt(named, i));
"#,
        r#"            _Utils.asRti(_Utils.arrayAt(named, i + 2)),
            genericContext,
          ) +
          ' ' +
          (JS_GET_FLAG('NAMED_SOURCE_NAMES')
              ? _namedParameterName(_Utils.asString(_Utils.arrayAt(named, i)))
              : _Utils.asString(_Utils.arrayAt(named, i)));
"#,
    ),
    (
        None,
        RTI,
        "String _functionRtiToString(\n  Rti functionType,\n",
        r#"/// The source name of a named parameter whose key the production profile
/// shortened (`dart.namedSourceName`).
String _namedParameterName(String key) =>
    JS('String', 'dart.namedSourceName(#)', key);

/// The position (`0, 3, 6…`) in `named` (triples of key, `required` and
/// type, sorted by key) of the `k ~/ 3`-th named parameter in the order of
/// the source names, the order the VM prints (an insertion sort: a method
/// called in a template is a live selector for the closed world).
int _namedParameterAt(Object named, int k) => JS('int', '''(() => {
  let order = [], n = 0;
  for (let i = 0; i < $named.length; i += 3) {
    let x = dart.namedSourceName($named[i]), j = n++;
    while (j > 0 && dart.namedSourceName($named[order[j - 1]]) > x) {
      order[j] = order[j - 1];
      j--;
    }
    order[j] = i;
  }
  return order[$k / 3];
})()''');

String _functionRtiToString(
  Rti functionType,
"#,
    ),
    (
        Some("DARTFORGE_JSPROD_FUTURE_PATHS"),
        "async/future_impl.dart",
        "  FutureOr<T> handleValue(S sourceResult) {\n    return _zone._runUnaryZoned<FutureOr<T>, S>(_zone, _onValue, sourceResult);\n",
        r#"  FutureOr<T> handleValue(S sourceResult) {
    var zone = _zone;
    if (identical(zone, _rootZone) && identical(Zone._current, _rootZone)) {
      return _onValue(sourceResult);
    }
    return zone._runUnaryZoned<FutureOr<T>, S>(zone, _onValue, sourceResult);
"#,
    ),
    (
        Some("DARTFORGE_JSPROD_AWAIT_CALLBACKS"),
        "_internal/js_dev_runtime/patch/async_patch.dart",
        r#"  FutureOr<dynamic> Function(dynamic) thenCallback = (result) =>
      bodyFunction(async_status_codes.SUCCESS, result);

  Function errorCallback = (dynamic error, StackTrace stackTrace) {
"#,
        r#"  FutureOr<dynamic> Function(dynamic)? thenCallback =
      unsafeCast(JS('', '#.\$awaitThen', bodyFunction));
  Function? errorCallback = unsafeCast(JS('', '#.\$awaitError', bodyFunction));
  if (thenCallback == null || errorCallback == null) {
    thenCallback =
        (result) => bodyFunction(async_status_codes.SUCCESS, result);
    errorCallback = (dynamic error, StackTrace stackTrace) {
"#,
    ),
    // The line between the two is the one that `DARTFORGE_JSPROD_AWAITED_ERRORS`
    // changes, before these.
    (
        Some("DARTFORGE_JSPROD_AWAIT_CALLBACKS"),
        "_internal/js_dev_runtime/patch/async_patch.dart",
        "    bodyFunction(async_status_codes.ERROR, wrappedException);\n  };\n",
        r#"      bodyFunction(async_status_codes.ERROR, wrappedException);
    };
    JS('', '#.\$awaitThen = #', bodyFunction, thenCallback);
    JS('', '#.\$awaitError = #', bodyFunction, errorCallback);
  }
"#,
    ),
    (
        Some("DARTFORGE_JSPROD_PRIMITIVE_SORT"),
        "_internal/js_dev_runtime/private/js_array.dart",
        "    if (compare == null) {\n      Sort.sort(\n        this,\n",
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
        this,
"#,
    ),
    // The text of a buffer (JS166).
    (
        super::NATIVE_TEXT,
        "_internal/js_dev_runtime/private/native_typed_data.dart",
        "abstract final class NativeByteBuffer extends JavaScriptObject\n    implements ByteBuffer {\n",
        r#"abstract final class NativeByteBuffer extends JavaScriptObject
    implements ByteBuffer {
  String toString() => "Instance of 'NativeByteBuffer'";

"#,
    ),
];
