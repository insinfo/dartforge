# JS218: the programs of the measurement and of the traces, with the limit of the page and with that of DDC.
R=$PWD; J=$R/target/release/dartforge-jsprod; mkdir -p /tmp/r /tmp/v; cd /tmp/v; cp $R/.ci-apps/lab/*.dart .
for l in 2 4; do for p in catch deep stack; do
  dart compile js -O$l --no-source-maps $([ $p = stack ] && echo --no-minify) -o /tmp/r/$p-dart2js-$l.js $p.dart > c.log 2>&1 || tail -5 c.log
  $J $p.dart -o /tmp/r/$p-ours-$l.js -O$l > c.log 2>&1 || tail -5 c.log; DARTFORGE_JSPROD_STACK_LIMIT=0 $J $p.dart -o /tmp/r/$p-before-$l.js -O$l > c.log 2>&1 || tail -5 c.log
  [ $p = catch ] || continue
  DARTFORGE_JSPROD_TRACE_IN_STACK=0 $J $p.dart -o /tmp/r/$p-message-$l.js -O$l > c.log 2>&1 || tail -5 c.log; DARTFORGE_JSPROD_QUEUE_MICROTASK=0 $J $p.dart -o /tmp/r/$p-promise-$l.js -O$l > c.log 2>&1 || tail -5 c.log
done; done; rm -f /tmp/r/*.deps
for p in /tmp/r/*.js; do { echo 'globalThis.self ??= globalThis;'; cat $p; } > x.js; timeout 120 node x.js > $p.txt 2>&1; echo "$(basename $p): exit $? $(stat -c %s $p) bytes, $(tail -1 $p.txt | cut -c1-80)"; done
for l in 2 4; do for w in ours before; do diff /tmp/r/stack-dart2js-$l.js.txt /tmp/r/stack-$w-$l.js.txt > /tmp/r/stack-$w-$l.diff && echo "stack $w $l equal" || { echo "stack $w $l differs"; head -30 /tmp/r/stack-$w-$l.diff; }; done; done
true
cp $R/.ci-apps/lab/h.cjs .; dart compile js -O1 -o t-d.js traces.dart > /dev/null 2>&1; node -r ./h.cjs t-d.js | sort > t-d.txt
for l in 1 2 3 4; do $J traces.dart -o t-o.js -O$l > /dev/null 2>&1; node -r ./h.cjs t-o.js | sort | diff t-d.txt - && echo "traces -O$l equal to dart2js" || echo "traces -O$l differ"; done
