//! What the emitter and the closed world both know of `dart:js_interop`.

/// The function of `dart:js_interop` that checks `x.isA<T>()` alone, null
/// included, for the `T` of that library called `js_type`: in Dart 3.14, where
/// `isA` takes any object (`NullableObjectUtilExtension`,
/// `shared_interop_transformer.dart`).
pub fn is_a_helper(js_type: &str, nullable: bool) -> Option<&'static str> {
    Some(match (js_type, nullable) {
        ("JSAny", false) => IS_JS_ANY,
        ("JSAny", true) => "_isNullableJSAny",
        ("JSObject", false) => "_isJSObject",
        ("JSObject", true) => "_isNullableJSObject",
        ("JSArray", false) => "_isJSArray",
        ("JSArray", true) => "_isNullableJSArray",
        ("JSTypedArray", false) => "_isJSTypedArray",
        ("JSTypedArray", true) => "_isNullableJSTypedArray",
        ("JSBoxedDartObject", false) => "_isJSBoxedDartObject",
        ("JSBoxedDartObject", true) => "_isNullableJSBoxedDartObject",
        ("JSExportedDartFunction", false) => "_isJSExportedDartFunction",
        ("JSExportedDartFunction", true) => "_isNullableJSExportedDartFunction",
        _ => return None,
    })
}

/// The check of `dart:js_interop` 3.14 that an object is a JavaScript value.
pub const IS_JS_ANY: &str = "_isJSAny";
