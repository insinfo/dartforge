// The thread-local variables of `dart:_vm` (SDK 3.14 on). The natives of the VM
// keep them in the thread, because its isolates of a group share the static
// fields marked `vm:shared`. Here the static fields of each isolate are its
// own, and so is this list: the variable `id` is at the index `id`.

final class ThreadLocal<T> {
  static final List<Object?> _slots = <Object?>[];

  /// What the slot of a variable without a value has.
  static const Object _unset = _Unset();

  static int _allocateId() {
    _slots.add(_unset);
    return _slots.length - 1;
  }

  static bool _hasValue(int id) => !identical(_slots[id], _unset);

  static Object? _getValue(int id) => _slots[id];

  static void _setValue(int id, Object? value) {
    _slots[id] = value;
  }

  static void _clearValue(int id) {
    _slots[id] = _unset;
  }
}

class _Unset {
  const _Unset();
}
