// What `../../ffi/ffi_native_finalizer_patch.dart` does not have: the members
// that `NativeFinalizer` gained after 3.6.

final class _NativeFinalizer {
  @override
  Pointer<NativeFinalizerFunction> get callback => _callback;
}
