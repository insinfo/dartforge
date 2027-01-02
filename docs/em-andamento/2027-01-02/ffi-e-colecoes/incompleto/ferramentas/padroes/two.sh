for v in 3.6.2 3.14.5; do perl -e 'alarm 90; exec @ARGV' /Volumes/DISK/tools/dart/$v/dart-sdk/bin/dart pat/p2.dart > pat/$v.out2 2>&1; echo "$v exit $? errors $(grep -c ': Error:' pat/$v.out2)"; done
