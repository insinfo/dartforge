#!/usr/bin/env bash
# probe7.sh: the texts of nullable function types in an executable, against the VM.
set -uo pipefail
cd "$(dirname "$0")"; F=$(cd ../../.. && pwd)/target/release/dartforge; O=$(cd ../../.. && pwd)/short-reports; mkdir -p $O /tmp/x; cp fn.dart /tmp/x; cd /tmp/x
timeout 60 dart fn.dart > vm.txt 2>&1; timeout 300 $F aot fn.dart fn; timeout 60 ./fn > ours.txt 2>&1; cat ours.txt; cp vm.txt ours.txt $O/; echo "== VM < > ours"; diff vm.txt ours.txt && echo "PROBE-DONE same"
