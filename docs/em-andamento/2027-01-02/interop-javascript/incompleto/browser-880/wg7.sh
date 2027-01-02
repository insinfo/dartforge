. target/tmp-macrust/ms/env.sh
J=target/tmp-macrust/h7/adv; cd $J; B=target/tmp-main/bin/$B7/dartforge-jsprod; export DARTFORGE_CACHE_DIR=$J/../j234/n/cache7; S=$DISK/tools/dart/3.6.2/dart-sdk/lib
for f in wg/*.dart; do n=$(basename $f .dart); $B $f -O1 --sdk $S -o rv-m/$n.js > rv-m/$n.log 2>&1 || head -3 rv-m/$n.log;  dart compile js -O1 --no-source-maps $f -o rv-d/$n.js > rv-d/$n.log 2>&1 || head -3 rv-d/$n.log; done
for d in rv-m rv-d; do cp mn-1/index.html mn-1/frame.html $d/; (cd $d; ls *.js | sed 's/\.js$//') > $d/list.txt; wc -l $d/list.txt; done
