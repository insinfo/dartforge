cd target/tmp-macrust/h7/fe149; B=target/tmp-main/bin/${1:-e6bc84eea}/dartforge
for v in 3.6.2 3.14.5; do S=$DISK/tools/dart/$v/dart-sdk; (for c in $(ls w); do $B analyze --format=json --sdk-path $S w/$c 2> /dev/null || true; done) > ours.$v.json; echo "$v $(wc -l < ours.$v.json)"; done
