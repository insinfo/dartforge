// A variable of the program or of a class whose `@Native` has the type of a function is a
// getter that calls it. Nothing writes it, also where nothing reads it.
import 'dart:ffi';
import 'dart:io' show Platform;

@Native<Int32 Function()>(symbol: 'getpid')
external final int pid;

@Native<Int32 Function()>(symbol: 'getpid', isLeaf: true)
external final int leaf;

@Native<Int32 Function()>(symbol: 'getpid')
external final int unused;

@Native<Pointer<Void> Function()>(symbol: 'getpid')
external final Pointer<Void> address;

@Native<Int32 Function()>()
external final int getppid;

class Process {
  @Native<Int32 Function()>(symbol: 'getpid')
  external static final int id;

  @Native<Int32 Function()>(symbol: 'getpid')
  external static final int unusedId;
}

mixin Parent {
  @Native<Int32 Function()>(symbol: 'getppid')
  external static final int parent;
}

enum Kind {
  one;

  @Native<Int32 Function()>(symbol: 'getpid')
  external static final int id;
}

extension Of on int {
  @Native<Int32 Function()>(symbol: 'getpid')
  external static final int id;
}

extension type Wrapped(int value) {
  @Native<Int32 Function()>(symbol: 'getpid')
  external static final int id;
}

/// The C library of Windows has no `getpid`.
void show(bool Function() check) => print(Platform.isWindows || check());

void main() {
  show(() => pid > 0);
  show(() => leaf == pid);
  show(() => address.address & 0xffffffff == pid);
  show(() => getppid > 0);
  show(() => Process.id == pid);
  show(() => Parent.parent == getppid);
  show(() => Kind.id == pid);
  show(() => Of.id == pid);
  show(() => Wrapped.id == pid);
  int read() => pid;
  show(() => [for (var i = 0; i < 3; i++) read()].toSet().length == 1);
}
