// Replaces `_internal/vm/lib/hash_factories.dart` (overlay `native_sdk/`). The
// same as SDK 3.6.2's, with the hash tables of a message at the end (marked
// "DartForge:").
// Copyright (c) 2022, the Dart project authors.  Please see the AUTHORS file
// for details. All rights reserved. Use of this source code is governed by a
// BSD-style license that can be found in the LICENSE file.

import "dart:_compact_hash"
    show
        DefaultMap,
        DefaultSet,
        CompactLinkedIdentityHashSet,
        CompactLinkedCustomHashSet,
        CompactLinkedCustomHashMap,
        CompactLinkedIdentityHashMap,
        copyKeepsHash,
        rebuildCopiedIndex;

import "dart:_internal" show patch, unsafeCast;

import "dart:typed_data" show Uint32List;

// The [LinkedHashMap] and [LinkedHashSet] factory constructors return different
// internal implementations depending on the supplied callback functions.

@patch
class LinkedHashMap<K, V> {
  @patch
  factory LinkedHashMap(
      {bool equals(K key1, K key2)?,
      int hashCode(K key)?,
      bool isValidKey(potentialKey)?}) {
    if (isValidKey == null) {
      if (hashCode == null) {
        if (equals == null) {
          return DefaultMap<K, V>();
        }
        hashCode = _defaultHashCode;
      } else {
        if (identical(identityHashCode, hashCode) &&
            identical(identical, equals)) {
          return CompactLinkedIdentityHashMap<K, V>();
        }
        equals ??= _defaultEquals;
      }
    } else {
      hashCode ??= _defaultHashCode;
      equals ??= _defaultEquals;
    }
    return CompactLinkedCustomHashMap<K, V>(equals, hashCode, isValidKey);
  }

  @patch
  factory LinkedHashMap.identity() => CompactLinkedIdentityHashMap<K, V>();
}

@patch
class LinkedHashSet<E> {
  @patch
  factory LinkedHashSet(
      {bool equals(E e1, E e2)?,
      int hashCode(E e)?,
      bool isValidKey(potentialKey)?}) {
    if (isValidKey == null) {
      if (hashCode == null) {
        if (equals == null) {
          return DefaultSet<E>();
        }
        hashCode = _defaultHashCode;
      } else {
        if (identical(identityHashCode, hashCode) &&
            identical(identical, equals)) {
          return CompactLinkedIdentityHashSet<E>();
        }
        equals ??= _defaultEquals;
      }
    } else {
      hashCode ??= _defaultHashCode;
      equals ??= _defaultEquals;
    }
    return CompactLinkedCustomHashSet<E>(equals, hashCode, isValidKey);
  }

  @patch
  factory LinkedHashSet.identity() => CompactLinkedIdentityHashSet<E>();
}

// DartForge: what a copied message asks for each object that may be a hash
// table, in the two steps of [rebuildCopiedIndex]: the linked tables are done
// there, the ones with buckets (`HashMap` and `HashSet`) here. An entry is in
// the bucket of the hash code its key had at the origin.
@pragma("vm:entry-point")
int _dartforgeRebuildCopiedIndex(Object object, int step) {
  final linked = rebuildCopiedIndex(object, step);
  if (linked >= 0) return linked;
  if (object is _HashMap) {
    return step == 0 ? _copiedMapNeeds(object) : _rebuildCopiedMap(object);
  }
  if (object is _HashSet) {
    return step == 0 ? _copiedSetNeeds(object) : _rebuildCopiedSet(object);
  }
  if (object is _HashMapIterator) {
    _keepOrderOfMapIterator(object);
    return 0;
  }
  if (object is _HashSetIterator) {
    _keepOrderOfSetIterator(object);
    return 0;
  }
  return -1;
}

int _copiedMapNeeds(_HashMap map) {
  if (map._elementCount == 0) return 0;
  if (map is _CustomHashMap) return 2;
  for (var entry in map._buckets) {
    for (; entry != null; entry = entry.next) {
      if (!copyKeepsHash(entry.key)) return map is _IdentityHashMap ? 1 : 2;
    }
  }
  return 0;
}

int _copiedSetNeeds(_HashSet set) {
  if (set._elementCount == 0) return 0;
  if (set is _CustomHashSet) return 2;
  for (var entry in set._buckets) {
    for (; entry != null; entry = entry.next) {
      if (!copyKeepsHash(entry.key)) return set is _IdentityHashSet ? 1 : 2;
    }
  }
  return 0;
}

// Asks for all the hash codes first: that may run code of the program, which
// may change the table. What the table has then goes in one by one, like in an
// `addAll`.

int _rebuildCopiedMap(_HashMap map) {
  // The set of the same kind knows the hash code of a key.
  final keys = unsafeCast<_HashSet>(map._newKeySet());
  final old = map._buckets;
  final stamp = map._modificationCount;
  final hashCodes = <int>[];
  for (var entry in old) {
    for (; entry != null; entry = entry.next) {
      hashCodes.add(keys._hashCode(entry.key));
    }
  }
  if (stamp != map._modificationCount) {
    final entries = map._buckets;
    map.clear();
    for (var entry in entries) {
      for (; entry != null; entry = entry.next) {
        map[entry.key] = entry.value;
      }
    }
    return 1;
  }
  final mask = old.length - 1;
  final buckets = List<_HashMapEntry?>.filled(old.length, null);
  int changed = 0;
  int i = 0;
  for (var entry in old) {
    for (; entry != null; entry = entry.next) {
      final hashCode = hashCodes[i++];
      if (hashCode != entry.hashCode) changed = 1;
      final index = hashCode & mask;
      buckets[index] =
          _HashMapEntry(entry.key, entry.value, hashCode, buckets[index]);
    }
  }
  map._buckets = buckets;
  return changed;
}

int _rebuildCopiedSet(_HashSet set) {
  final old = set._buckets;
  final stamp = set._modificationCount;
  final copy = unsafeCast<_HashSet>(set._newSet());
  int changed = 0;
  for (var entry in old) {
    for (; entry != null; entry = entry.next) {
      final hashCode = copy._hashCode(entry.key);
      if (hashCode != entry.hashCode) changed = 1;
      copy._addEntry(
          entry.key, hashCode, hashCode & (copy._buckets.length - 1));
    }
  }
  if (stamp != set._modificationCount) {
    final entries = set._buckets;
    set.clear();
    for (var entry in entries) {
      for (; entry != null; entry = entry.next) {
        set.add(entry.key);
      }
    }
    return 1;
  }
  set._buckets = copy._buckets;
  return changed;
}

// The new buckets have another order, so an iterator that arrives under way
// takes what is left of the old one with it, in entries of its own. It is
// done before any table of the message is.
// TODO: a value replaced in the map after the arrival does not show in an
// iterator of the values that arrived under way.
void _keepOrderOfMapIterator(_HashMapIterator iterator) {
  final entry = iterator._entry;
  final map = iterator._map;
  if (entry == null || _copiedMapNeeds(map) == 0) return;
  final first = _HashMapEntry(entry.key, entry.value, 0, null);
  var last = first;
  void add(_HashMapEntry? rest) {
    for (; rest != null; rest = rest.next) {
      last = last.next = _HashMapEntry(rest.key, rest.value, 0, null);
    }
  }

  add(entry.next);
  final buckets = map._buckets;
  for (int i = iterator._index; i < buckets.length; i++) {
    add(buckets[i]);
  }
  iterator._entry = first;
  iterator._index = buckets.length;
}

void _keepOrderOfSetIterator(_HashSetIterator iterator) {
  final set = iterator._set;
  if (iterator._index == 0 || _copiedSetNeeds(set) == 0) return;
  final rest = <Object?>[];
  for (var entry = iterator._next; entry != null; entry = entry.next) {
    rest.add(entry.key);
  }
  final buckets = set._buckets;
  for (int i = iterator._index; i < buckets.length; i++) {
    for (var entry = buckets[i]; entry != null; entry = entry.next) {
      rest.add(entry.key);
    }
  }
  // A set of the same type makes the entries, all in its first bucket; it
  // never counts more than one, so it does not grow.
  final entries = unsafeCast<_HashSet>(set._newSet());
  for (int i = rest.length - 1; i >= 0; i--) {
    entries._elementCount = 0;
    entries._addEntry(rest[i], 0, 0);
  }
  iterator._next = entries._buckets[0];
  iterator._index = buckets.length;
}
