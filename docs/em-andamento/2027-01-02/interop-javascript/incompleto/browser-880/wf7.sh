. target/tmp-macrust/ms/env.sh
J=target/tmp-macrust/h7/adv; cd $J; B=target/tmp-main/bin/$B7/dartforge-jsprod; export DARTFORGE_CACHE_DIR=$J/../j234/n/cache7; S=$DISK/tools/dart/3.6.2/dart-sdk/lib
for f in wf/*.dart; do n=$(basename $f .dart); for l in 1 4; do $B $f -O$l --sdk $S -o fw-m$l/$n.js > fw-m$l/$n.log 2>&1 || head -3 fw-m$l/$n.log; $B $f -O$l --sdk $J/../j234/sim7/lib -o fw-n$l/$n.js > fw-n$l/$n.log 2>&1 || head -3 fw-n$l/$n.log; done; dart compile js -O1 --no-source-maps $f -o fw-d/$n.js > fw-d/$n.log 2>&1 || head -3 fw-d/$n.log; done
for d in fw-m1 fw-n1 fw-m4 fw-n4 fw-d; do cp mn-1/index.html mn-1/frame.html $d/; (cd $d; ls *.js | sed 's/\.js$//') > $d/list.txt; wc -l $d/list.txt; done
