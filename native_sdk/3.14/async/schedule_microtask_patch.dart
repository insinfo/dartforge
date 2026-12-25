// The hooks of Dart 3.14 around the microtasks. The VM profiles them with
// `--profile-microtasks`, a flag that no executable of DartForge has.

@patch
void _beforeScheduleMicrotaskCallback() {}

@patch
void _beforeSchedulePriorityCallback() {}

@patch
void Function() _microtaskEntryCallback(_AsyncCallbackEntry entry) =>
    entry.callback;
