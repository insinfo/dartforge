#!/bin/bash
# remote.sh BROWSER WWW RESULTS PAGE: the driver in a browser of the MacBook (chrome, firefox or webkit),
# through an ssh reverse tunnel, with a throwaway profile under ~/dfwork.
W=$(cd "$(dirname "$0")/.." && pwd); B=$1; P=8791; URL="http://127.0.0.1:$P/$4"; LIMIT=${LIMIT:-14400}
rm -rf "$3"; IDLE=${IDLE:-400} python3 "$W/web/server.py" $P "$2" "$3" > /dev/null & S=$!
trap 'kill $S 2>/dev/null' EXIT; sleep 1
ssh $MACBOOK 'mkdir -p ~/dfwork/web' && scp -q "$W/web/wkhost.m" "$W/web/mac.sh" $MACBOOK:dfwork/web/
ssh -o ExitOnForwardFailure=yes -R 127.0.0.1:$P:127.0.0.1:$P $MACBOOK "caffeinate -i bash ~/dfwork/web/mac.sh $B '$URL' $LIMIT" > "$3.log" 2>&1 & R=$!
wait $S; ssh $MACBOOK 'touch ~/dfwork/web/stop'; wait $R
