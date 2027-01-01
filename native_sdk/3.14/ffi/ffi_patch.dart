// What `../../ffi/ffi_patch.dart` cannot give the SDK 3.14, whose arrays have a
// field for the variable length and the list views `elements` (`versions` of
// `libraries.json` takes the rest from that file). The VM's front end rewrites
// these members (`pkg/vm/lib/modular/transformations/ffi`); here the types
// arrive at run time.

final class Array<T extends NativeType> extends _Compound {
  /// DartForge: the size in bytes of the innermost element (the VM's transformer
  /// puts it as a constant in each access; here it travels in the object).
  final int _elementBytes;

  @pragma("vm:entry-point")
  Array._(
    super._typedDataBase,
    super._offsetInBytes,
    this._size,
    this._variableLength,
    this._nestedDimensions, [
    this._elementBytes = 0,
  ]) : super._fromTypedDataBase();
}

/// The index in `Abi.values`. The runtime numbers the list of 3.6.2, which has
/// neither `iosArm64e` (10) nor `macosArm64e` (19).
int _abi() {
  final abi = _runtimeAbi();
  return abi < 10
      ? abi
      : abi < 18
      ? abi + 1
      : abi + 2;
}

@pragma("vm:external-name", "DartForge_ffi_abi")
external int _runtimeAbi();

/// `NativeCallable.isolateGroupBound` (`redirected_ffi_call`): not implemented.
NativeCallable<T> _dartforgeCallableGroupBound<T extends Function>(
  Function callback, {
  Object? exceptionalReturn,
}) => throw UnsupportedError(
  'dartforge does not implement NativeCallable.isolateGroupBound yet.',
);

/// The `@Array(…)` field of a struct (`lower/ffi.rs`): the first dimension is
/// variable when `size` is 0 or negative (then, the complement of the size).
@pragma("vm:entry-point")
Array<Never> _dartforgeArray(
  Object base,
  int byteOffset,
  int size,
  List<int> dimensions,
  int elementBytes,
) => Array<Never>._(
  base,
  byteOffset,
  size < 0 ? ~size : size,
  size <= 0,
  dimensions,
  elementBytes,
);

@patch
extension ArrayArray<T extends NativeType> on Array<Array<T>> {
  @patch
  Array<T> operator [](int index) {
    _checkIndex(index);
    return Array<T>._(
      _typedDataBase,
      _offsetInBytes + index * _nestedDimensionsFlattened * _elementBytes,
      _nestedDimensionsFirst,
      false,
      _nestedDimensionsRest,
      _elementBytes,
    );
  }

  @patch
  List<Array<T>> get elements => _ArrayArrayList<T>(this, _elementBytes);
}

class _ArrayArrayList<T extends NativeType>
    with ListMixin<Array<T>>, FixedLengthListMixin<Array<T>> {
  @override
  Array<T> operator [](int index) => _array[index];
}

@patch
extension StructArray<T extends Struct> on Array<T> {
  @patch
  List<T> get elements => _ArrayList<T>(
    this,
    _sizeOfNative(T),
    (base, offset) => _compoundOfType(T, base, offset) as T,
  );
}

@patch
extension UnionArray<T extends Union> on Array<T> {
  @patch
  List<T> get elements => _ArrayList<T>(
    this,
    _sizeOfNative(T),
    (base, offset) => _compoundOfType(T, base, offset) as T,
  );
}

@patch
extension AbiSpecificIntegerArray<T extends AbiSpecificInteger> on Array<T> {
  @patch
  List<int> get elements => _AbiSpecificIntegerArrayList<T>(
    this,
    (array, index) => array[index],
    (array, index, value) => array[index] = value,
  );
}

@patch
extension StructPointer<T extends Struct> on Pointer<T> {
  @patch
  T refWithFinalizer(
    Pointer<NativeFinalizerFunction> finalizer, {
    Pointer<Void>? token,
  }) => _compoundOfType(
    T,
    _finalizedBytes(this, finalizer, token, _sizeOfNative(T)),
    0,
  ) as T;
}

@patch
extension UnionPointer<T extends Union> on Pointer<T> {
  @patch
  T refWithFinalizer(
    Pointer<NativeFinalizerFunction> finalizer, {
    Pointer<Void>? token,
  }) => _compoundOfType(
    T,
    _finalizedBytes(this, finalizer, token, _sizeOfNative(T)),
    0,
  ) as T;
}

/// The `size` bytes at `pointer`, which `finalizer` frees when they are not
/// reachable: the base of the compound that `refWithFinalizer` gives.
Uint8List _finalizedBytes(
  Pointer pointer,
  Pointer<NativeFinalizerFunction> finalizer,
  Pointer<Void>? token,
  int size,
) =>
    pointer.cast<Uint8>().asTypedList(size, finalizer: finalizer, token: token);
