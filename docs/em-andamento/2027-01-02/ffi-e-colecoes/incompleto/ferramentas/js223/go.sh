cd $(dirname $0); . ../env.sh; L=$PWD/../fichas/lib; mkdir -p o
for p in hello small asyncs ../json/web ../js190/dom/dom_todo; do n=$(basename $p); for v in main edit; do S=$L/sdkp/lib; [ $v = edit ] && S=$PWD/sdk/lib
  for l in 2 4; do DARTFORGE_CACHE_DIR=$PWD/cache-$v DARTFORGE_JSPROD_SDK_PATCHES=0 DARTFORGE_SDK_LIB=$S perl -e 'alarm 100; exec @ARGV' ../bin/jsprod-main $p.dart -O$l -o o/$n-$l-$v.js > o/log 2>&1 || { echo "$n $v fails"; tail -2 o/log; }; done; done
  for l in 2 4; do echo "$n -O$l $(wc -c < o/$n-$l-main.js) $(wc -c < o/$n-$l-edit.js) gz $(gzip -9c o/$n-$l-main.js | wc -c) $(gzip -9c o/$n-$l-edit.js | wc -c)"; done; done
for n in hello small asyncs; do for l in 2 4; do cmp <($NODE o/$n-$l-main.js 2>&1) <($NODE o/$n-$l-edit.js 2>&1) && echo same; done; done
