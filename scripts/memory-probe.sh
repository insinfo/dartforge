#!/bin/bash
# Peak memory and time of `dartforge aot` on Linux, with an empty and with a filled cache (proof only).
mkdir -p memory && cd memory
cat > hello.dart <<'D'
void main() => print('hello');
D
cat > apply3.dart <<'D'
class F {
  call([p1]) => "call";
  noSuchMethod(Invocation invocation) => "NSM";
}

class G {
  call() => '42';
  noSuchMethod(Invocation invocation) => invocation;
}

class H {
  call(required, {a}) => required + a;
}

void rejected(void Function() f) {
  try {
    f();
    print('accepted');
  } on NoSuchMethodError {
    print('rejected');
  }
}

main() {
  print(Function.apply(new F(), []));
  print(Function.apply(new F(), [1]));
  rejected(() => Function.apply(new F(), [1, 2]));
  rejected(() => Function.apply(new G(), [1], {#a: 42}));
  print(Function.apply(new H(), [1], {#a: 42}));
}
D
cat > nan.dart <<'D'
import 'dart:typed_data';

void main() {
  final bits = ByteData(8)..setUint32(0, 0xfff80000);
  final nan = bits.getFloat64(0);
  print(nan);
  print(Float64x2(nan, 1));
}
D
dart run nan.dart
cat > run.py <<'D'
import resource, subprocess, sys, time
start = time.time(); code = subprocess.run(sys.argv[2:], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode
use = resource.getrusage(resource.RUSAGE_CHILDREN)
print(f"{sys.argv[1]}: exit {code}, peak of the largest process {use.ru_maxrss // 1024} MB, {time.time() - start:.1f} s, user {use.ru_utime:.1f} s")
D
for option in "" --optimize; do for p in hello apply3; do
  export DARTFORGE_CACHE_DIR=$PWD/cache-$p$option
  for cache in empty filled filled; do python3 run.py "$p [$option] cache $cache" ../target/release/dartforge aot $p.dart $p.out $option; done
  ./$p.out | tr '\n' ' '; echo
done; done
free -m | head -2; nproc
