//! The patches of `PATCHES` whose text is another one in SDK 3.14, not only in
//! other lines, in the same format and with the same switches: the reason of each
//! is there. What only exists here is what 3.14 changed in the runtime under the
//! emitter: the method tear-offs.

use super::Patch;

const OPERATIONS: &str = "_internal/js_dev_runtime/private/ddc_runtime/operations.dart";
const CLASSES: &str = "_internal/js_dev_runtime/private/ddc_runtime/classes.dart";
const INTERCEPTORS: &str = "_internal/js_dev_runtime/private/interceptors.dart";
const RTI: &str = "_internal/js_shared/lib/rti.dart";
const CUSTOM_HASH_MAP: &str = "_internal/js_dev_runtime/private/custom_hash_map.dart";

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
/// to `obj` (`super.name`), whose type is the one of the class `holder`.
bind(obj, name, method, [providedType, holder]) {
  if (obj == null) obj = jsNull;
  if (method == null) method = JS('', '#[#]', obj, name);
  var f = JS('', '#.bind(#)', method, obj);
  JS('', '#._boundObject = #', f, obj);
  JS('', '#._boundMethod = #', f, method);
  if (holder == null) holder = getTypeSignatureContainer(obj);
  var methods = getMethods(holder);
  var methodType =
      providedType ??
      (methods == null
          ? null
          : rtiFromSignature(obj, JS<Object?>('', '#[#]', methods, name)));
  // Native JavaScript methods do not have Dart signatures attached that need
  // to be copied.
  if (methodType != null) {
    if (rti.isGenericFunctionType(methodType)) {
      // Attach the default type argument values to the new function in case
      // they are needed for a dynamic call.
      var defaultTypeArgs = rtiFromSignature(
        obj,
        JS<Object?>('', '#[#]', getMethodsDefaultTypeArgs(holder), name),
      );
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
        r#"    return JS<bool>(
      '!',
      '# === #._boundObject '
          '&& #._boundName === #._boundName '
          '&& #._boundMethodTarget === #._boundMethodTarget',
      boundObj,
      otherFn,
      originalFn,
      otherFn,
      originalFn,
      otherFn,
    );"#,
        r#"    return JS<bool>(
      '!',
      '# === #._boundObject && #._boundMethod === #._boundMethod',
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
    // What is not an object of Dart (JS190, JS191).
    (
        super::HOST_OBJECTS,
        OPERATIONS,
        r##"  if (JS<bool>('!', '#[#] !== void 0 && !(# instanceof #)', obj,
      extensionSymbol('toString'), obj, JS_CLASS_REF(Object))) {
"##,
        r##"  if (JS_GET_FLAG('HOST_VALUES') && isHostObject(obj)
      ? _hostClass(obj) != null && !_isForged(obj)
      : JS<bool>('!', '#[#] !== void 0 && !(# instanceof #)', obj,
          extensionSymbol('toString'), obj, JS_CLASS_REF(Object))) {
"##,
    ),
    (
        super::HOST_OBJECTS,
        OPERATIONS,
        r##"Object noSuchMethodTearoff(context) {
"##,
        r##"Object noSuchMethodTearoff(context) {
  if (JS_GET_FLAG('HOST_VALUES') && context != null && isHostObject(context)) {
    return _hostNoSuchMethodTearoff(context);
  }
"##,
    ),
    (
        super::HOST_OBJECTS,
        OPERATIONS,
        r##"        JS<bool>('!', '#[#] != null', obj, extensionSymbol(name))) {
"##,
        r##"        (JS_GET_FLAG('HOST_VALUES')
            ? _hostHasMember(obj, extensionSymbol(name))
            : JS<bool>('!', '#[#] != null', obj, extensionSymbol(name)))) {
"##,
    ),
    (
        super::HOST_OBJECTS,
        OPERATIONS,
        r##"  final tear = JS<Object>('!', '() => String(#)', obj);
"##,
        r##"  if (JS_GET_FLAG('HOST_VALUES')) return _hostTextTearoff(obj);
  final tear = JS<Object>('!', '() => String(#)', obj);
"##,
    ),
    // The keys of their own of the `NaN` in the slots of a bucket of a
    // `CustomHashMap` (JS382, see `PATCHES`), in the methods of 3.14, which
    // check that the map did not change while `equals` ran.
    (
        None,
        CUSTOM_HASH_MAP,
        r##"            if (modifications == _modifications) {
              V value = JS('', '#.get(#)', _map, k);
"##,
        r##"            if (modifications == _modifications) {
              V value = JS('', '#.get(#)', _map,
                  JS<bool>('!', '# === #', k, k) ? k : JS('', '#.nan(#, #)', _map, bucket, i));
"##,
    ),
    (
        None,
        CUSTOM_HASH_MAP,
        r##"      var bucket = JS('', '#.get(#)', _keyMap, hash);
      if (bucket == null) {
        JS('', '#.set(#, [#])', _keyMap, hash, key);
      } else {
        var modifications = _modifications;
        var equals = _equals;
        for (int i = 0, n = JS<int>('!', '#.length', bucket); ;) {
          K k = JS('', '#[#]', bucket, i);
          if (equals(k, key)) {
            if (modifications != _modifications) break concurrentModification;
            key = k;
            break;
          }
          if (++i >= n) {
            // Check for modification before adding key to bucket.
            if (modifications != _modifications) break concurrentModification;
            JS('', '#.push(#)', bucket, key);
            break;
          }
        }
      }
      JS('', '#.set(#, #)', _map, key, value);
"##,
        r##"      var bucket = JS('', '#.get(#)', _keyMap, hash);
      // The key in [_map]: that of the slot found, or of the new one.
      Object? slot = key;
      if (bucket == null) {
        bucket = JS('', '[#]', key);
        JS('', '#.set(#, #)', _keyMap, hash, bucket);
      } else {
        var modifications = _modifications;
        var equals = _equals;
        for (int i = 0, n = JS<int>('!', '#.length', bucket); ;) {
          K k = JS('', '#[#]', bucket, i);
          if (equals(k, key)) {
            if (modifications != _modifications) break concurrentModification;
            slot = JS<bool>('!', '# === #', k, k) ? k : JS('', '#.nan(#, #)', _map, bucket, i);
            break;
          }
          if (++i >= n) {
            // Check for modification before adding key to bucket.
            if (modifications != _modifications) break concurrentModification;
            JS('', '#.push(#)', bucket, key);
            break;
          }
        }
      }
      if (JS<bool>('!', '# !== #', slot, slot)) {
        slot = JS('', '#.nan(#, #.length - 1)', _map, bucket, bucket);
      }
      JS('', '#.set(#, #)', _map, slot, value);
"##,
    ),
    (
        None,
        CUSTOM_HASH_MAP,
        r##"          if (modifications == _modifications) {
            return JS('', '#.get(#)', _map, k);
"##,
        r##"          if (modifications == _modifications) {
            return JS('', '#.get(#)', _map,
                JS<bool>('!', '# === #', k, k) ? k : JS('', '#.nan(#, #)', _map, bucket, i));
"##,
    ),
    (
        None,
        CUSTOM_HASH_MAP,
        r##"    if (_modifications == modifications) {
      if (bucket == null) {
        JS('', '#.set(#, [#])', keyMap, hash, key);
      } else {
        JS('', '#.push(#)', bucket, key);
      }
      JS('', '#.set(#, #)', _map, key, value);
"##,
        r##"    if (_modifications == modifications) {
      if (bucket == null) {
        bucket = JS('', '[#]', key);
        JS('', '#.set(#, #)', keyMap, hash, bucket);
      } else {
        JS('', '#.push(#)', bucket, key);
      }
      JS('', '#.set(#, #)', _map,
          JS<bool>('!', '# === #', key, key)
              ? key
              : JS('', '#.nan(#, #.length - 1)', _map, bucket, bucket),
          value);
"##,
    ),
    (
        None,
        CUSTOM_HASH_MAP,
        r##"          if (modifications == _modifications) {
            if (n == 1) {
              JS('', '#.delete(#)', keyMap, hash);
            } else {
              JS('', '#.splice(#, 1)', bucket, i);
            }
            var map = _map;
            V value = JS('', '#.get(#)', map, k);
            JS('', '#.delete(#)', map, k);
"##,
        r##"          if (modifications == _modifications) {
            var map = _map;
            Object? slot =
                JS<bool>('!', '# === #', k, k) ? k : JS('', '#.nan(#, #)', map, bucket, i);
            if (n == 1) {
              JS('', '#.delete(#)', keyMap, hash);
            } else {
              JS('', '#.splice(#, #)', map, bucket, i);
            }
            V value = JS('', '#.get(#)', map, slot);
            JS('', '#.delete(#)', map, slot);
"##,
    ),
];
