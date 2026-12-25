// Replaces `_internal/vm/lib/identical_patch.dart` (overlay `native_sdk/`,
// P5d): the original content, plus the `_dartforge*` functions with which the
// DartForge runtime builds the errors it throws itself (a failing cast,
// `assert`, range, `!` on null) as the source's objects — the `dart:core`
// registration hands their addresses to the runtime
// (`dartforge_register_helper`).

part of "core_patch.dart";

@patch
@pragma("vm:recognized", "other")
@pragma("vm:exact-result-type", bool)
@pragma("vm:external-name", "Identical_comparison")
external bool identical(Object? a, Object? b);

@patch
@pragma("vm:entry-point", "call")
int identityHashCode(Object? object) => object._identityHashCode;

// A copied key can have a different identity hash in the receiving heap.
@pragma("vm:entry-point")
int _dartforgeRehashExpando(Object object) {
  if (object is! Expando) return -1;
  object._rehash();
  return 1;
}

@pragma("vm:entry-point")
Object _dartforgeTypeError(String message) =>
    new _TypeError._create("", 0, 0, message);

@pragma("vm:entry-point")
Object _dartforgeAssertionError(Object? message) => new AssertionError(message);

// A failed `assert` of the program: the VM's `_AssertionError`, with the
// condition's source, the script's URI and its line and column
// (`AssertionError_throwNew`).
@pragma("vm:entry-point")
Object _dartforgeAssertionFailure(Object? message, String failedAssertion,
        String url, int line, int column) =>
    new _AssertionError._create(failedAssertion, url, line, column, message);

@pragma("vm:entry-point")
Object _dartforgeRangeError(int value, int minimum, int maximum, String? name) =>
    new RangeError.range(value, minimum, maximum, name);

@pragma("vm:entry-point")
Object _dartforgeStateError(String message) => new StateError(message);

// The `FormatException` the runtime throws (`int.parse`, the zlib filters):
// the SDK's real class, which the program's `catch` and `e.message` see.
@pragma("vm:entry-point")
Object _dartforgeFormatError(String message, Object? source, int offset) =>
    new FormatException(message, source, offset < 0 ? null : offset);

@pragma("vm:entry-point")
Object _dartforgeUnsupportedError(String? message) =>
    new UnsupportedError(message ?? "");

@pragma("vm:entry-point")
Object _dartforgeArgumentError(Object? message, String? name) =>
    new ArgumentError(message, name);

@pragma("vm:entry-point")
Object _dartforgeArgumentErrorValue(
        Object? value, String? name, String? message) =>
    new ArgumentError.value(value, name, message);

// Calling a closure with an incompatible arity must throw the SDK's real
// class; the runtime's synthetic id 1012 takes part neither in method
// dispatch nor in the subtype graph of the library compiled from source.
@pragma("vm:entry-point")
Object _dartforgeCallError(String name) =>
    new NoSuchMethodError.withInvocation(
        null, new Invocation.method(new Symbol(name), const []));

/// The selector the receiver's class does not have (`type`: 0 method, 1
/// getter, 2 setter): as on the VM, the receiver's `noSuchMethod` gets the
/// `Invocation`; its result is the call's. A private `name` ends with the mark of
/// its library, after an `@`. 3 is a setter the class does not have at all: the VM
/// puts the `=` after the mark of a private one, so its symbol is shown without
/// it, unlike that of the forwarder of a member of its interface (2). With 4 added to `type`, the member is
/// a private one that the receiver's class cannot implement: that throws without
/// calling `noSuchMethod`.
@pragma("vm:entry-point")
Object? _dartforgeNoSuchMethod(
    Object? receiver,
    int type,
    String name,
    List<Object?> positional,
    List<String> names,
    List<Object?> values,
    List<Type> types) {
  // The VM's `_InvocationMirror` of a dynamic call (level 0), so that
  // `NoSuchMethodError.toString` gives its detailed text ("Class 'C' has no
  // instance getter 'x'. Receiver: ... Tried calling: x").
  final Invocation invocation;
  final kind = type & 3;
  if (kind == 1) {
    invocation = new _InvocationMirror._withType(
        new Symbol(name), _InvocationMirror._GETTER, null, null, null);
  } else if (kind >= 2) {
    final mark = kind == 3 ? -1 : name.indexOf("@");
    invocation = new _InvocationMirror._withType(
        new Symbol(mark < 0 ? "$name=" : name.replaceRange(mark, mark, "=")),
        _InvocationMirror._SETTER,
        null,
        new List<Object?>.unmodifiable(
            [positional.isEmpty ? null : positional[0]]),
        null);
  } else {
    final named = <Symbol, Object?>{};
    for (var i = 0; i < names.length; i++) {
      named[new Symbol(names[i])] = values[i];
    }
    invocation = new _InvocationMirror._withType(
        new Symbol(name),
        _InvocationMirror._METHOD,
        types.isEmpty ? const <Type>[] : new List<Type>.unmodifiable(types),
        // Unmodifiable, as the VM's mirror (`invocation.namedArguments.clear()`
        // throws `UnsupportedError`).
        positional.isEmpty
            ? const <Object?>[]
            : new List<Object?>.unmodifiable(positional),
        named.isEmpty
            ? const <Symbol, Object?>{}
            : new Map<Symbol, Object?>.unmodifiable(named));
  }
  if (type != kind) {
    throw new NoSuchMethodError.withInvocation(receiver, invocation);
  }
  return receiver.noSuchMethod(invocation);
}

@pragma("vm:entry-point")
Object _dartforgeEmptyStackTrace() => StackTrace.empty;

/// The `Uri.base` hook the embedder installs at startup
/// (`DartUtils::PrepareCoreLibrary`: `dart:io`'s `_getUriBaseClosure`).
@pragma("vm:entry-point")
void _dartforgeSetBaseUri(_UriBaseClosure hook) {
  _uriBaseClosure = hook;
}
