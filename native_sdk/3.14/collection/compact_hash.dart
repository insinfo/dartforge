// What `../../collection/compact_hash.dart` cannot give the SDK 3.14: the base
// classes of the tables, which have other names there and are no longer behind
// an interface (`versions` of `libraries.json` takes the rest from that file).

// The name the declarations of the other file use.
typedef _HashVMBase = _LinkedHashBase;

// On the VM the fields are injected into the class and read by recognized
// accessors; here they are real fields, as in `_HashVMBase` of the other file.
abstract class _LinkedHashBase {
  Uint32List? _indexDf;
  Uint32List get _index => _indexDf!;
  void set _index(Uint32List value) {
    _indexDf = value;
  }

  int _hashMask = _HashBase._UNINITIALIZED_HASH_MASK;

  List _data = _uninitializedData;

  int _usedData = 0;

  int _deletedKeys = 0;

  _LinkedHashBase() {
    _indexDf = _uninitializedIndex;
  }

  // See `_HashVMBase._dfConstAdd` of the other file.
  @pragma("vm:entry-point")
  void _dfConstAdd(Object? element) {
    final List data = _data;
    if (_usedData == data.length) {
      final grown = List<Object?>.filled(
        data.length < 4 ? 8 : data.length * 2,
        null,
      );
      for (int i = 0; i < _usedData; i++) {
        grown[i] = data[i];
      }
      _data = grown;
    }
    _data[_usedData++] = element;
  }
}

// The index of a constant is created at the first lookup.
abstract class _LinkedHashImmutableBase extends _LinkedHashBase {
  _LinkedHashImmutableBase() {
    _indexDf = null;
  }

  Uint32List? get _indexNullable => _indexDf;
  Uint32List get _index => _indexNullable!;
}

// The VM hashes the keys here and keeps them in the constant; ours hashes at the
// first lookup, like every constant map.
_ConstMap<K, V> createConstMapFromMapOfDeeplyImmutables<K, V>(Map<K, V> map) {
  final source = _Map<K, V>();
  map.forEach((K key, V value) {
    source[key] = value;
  });
  return _ConstMap<K, V>._fromSource(source);
}
