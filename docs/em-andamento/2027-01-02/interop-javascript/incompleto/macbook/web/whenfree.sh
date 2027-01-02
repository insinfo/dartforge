#!/bin/bash
# whenfree.sh COMMAND...: waits until the MacBook has been idle (load under 1.2 twice, one minute apart, no rustc), then runs COMMAND.
n=0; while [ $n -lt 2 ]; do sleep 60; if ssh $MACBOOK 'pgrep rustc >/dev/null && exit 1; uptime | sed "s/.*averages*: //" | awk "{exit !(\$1 < 1.2)}"'; then n=$((n+1)); else n=0; fi; done; exec "$@"
