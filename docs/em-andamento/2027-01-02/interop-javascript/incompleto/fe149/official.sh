cd target/tmp-macrust/h7/fe149
for v in 3.6.2 3.14.5; do $DISK/tools/dart/$v/dart-sdk/bin/dart analyze --format=json w > off.$v.json 2> off.$v.err; echo "$v exit $? $(wc -c < off.$v.json)"; done
