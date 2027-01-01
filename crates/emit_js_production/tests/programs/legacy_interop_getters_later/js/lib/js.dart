// The annotations of `package:js` 0.6.7, known by the name of their library.
library js;

export 'dart:js' show allowInterop, allowInteropCaptureThis;

class JS {
  final String? name;
  const JS([this.name]);
}

class _Anonymous {
  const _Anonymous();
}

class _StaticInterop {
  const _StaticInterop();
}

const _Anonymous anonymous = _Anonymous();
const _StaticInterop staticInterop = _StaticInterop();
