#!/usr/bin/env bash
# The module's loop returns to the host between timers: base and new against the VM.
set -uo pipefail
node --version; status=0
for p in .ci-cost/timer_order.dart tests/wasm/w3/timers.dart tests/wasm/w3/hello.dart; do
  n=$(basename $p .dart); dart $p > /tmp/$n.vm 2>/dev/null; echo "exit $?" >> /tmp/$n.vm
  for t in base new; do for o in "" --optimize; do
    /tmp/target-$t/release/dartforge compile-wasm $p -o /tmp/$n-$t.wasm $o > /tmp/wasm.log 2>&1 || { tail -5 /tmp/wasm.log; status=1; continue; }
    node --experimental-wasm-exnref runtime/wasm/run_node.mjs /tmp/$n-$t.wasm > /tmp/$n-$t.out 2>/tmp/$n-$t.err; echo "exit $?" >> /tmp/$n-$t.out
    if cmp -s /tmp/$n.vm /tmp/$n-$t.out; then r=same; else r=DIFFERS; diff /tmp/$n.vm /tmp/$n-$t.out; tail -3 /tmp/$n-$t.err; [ $t = new ] && status=1; fi
    echo "wasm $n $t ${o:-plain} $(stat -c %s /tmp/$n-$t.wasm) bytes: $r"
  done; done
done
echo WASM-DONE; exit $status
