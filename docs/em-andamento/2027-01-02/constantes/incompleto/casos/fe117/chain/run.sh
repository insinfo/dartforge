cd "$(dirname "$0")"
S=/path/to/tools/dart; M=../../../tri/bin/m7/dartforge
t(){ local a=$(perl -MTime::HiRes=time -e 'print time'); "$@" > out.txt 2>&1; local r=$?; perl -MTime::HiRes=time -e "printf '%.1fs rc=$r ', time-$a"; tail -c 120 out.txt | tr '\n' ' '; echo; }
for f in and or ifnull unreached sum value; do for v in 3.6.2 3.14.5; do echo -n "$f vm $v: "; t $S/$v/dart-sdk/bin/dart run $f.dart; echo -n "$f js $v: "; t $S/$v/dart-sdk/bin/dart compile js -O1 -o o.js $f.dart; done; done
M=vm,d1,exe,opt,dev,p1 bash /tmp/work/ck7.sh $PWD/{and,or,ifnull,unreached,sum,value}.dart
