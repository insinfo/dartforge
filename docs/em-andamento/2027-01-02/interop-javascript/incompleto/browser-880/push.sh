#!/bin/bash
# push.sh DIR: sends the compiled programs of DIR to the MacBook, runs them in its Chrome 103 and brings DIR.87.txt back
cd target/tmp-macrust/h7/adv; d=$1
COPYFILE_DISABLE=1 tar --no-xattrs --no-mac-metadata -czf send.$d.tgz $d/*.js $d/*.html $d/list.txt && ssh $MACBOOK "cd ~/dfwork/rust/adv && tar xzf - 2>&1 | tail -2" < send.$d.tgz && scp -q page.sh $MACBOOK:dfwork/rust/adv/ && s=$(date +%s)
ssh $MACBOOK "cd ~/dfwork/rust/adv && nice caffeinate -i bash page.sh $d" 2>&1 | grep -v '^\[' | tail -3; echo "$(($(date +%s) - s)) s"
scp -q $MACBOOK:dfwork/rust/adv/$d.txt $d.txt; scp -q $MACBOOK:dfwork/rust/adv/$d.served $d.served; rm -f "send.${d:?}.tgz"
