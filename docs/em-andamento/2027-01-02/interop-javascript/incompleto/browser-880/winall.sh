cd target/tmp-macrust/h7/adv
ssh $MACBOOK 'cd ~/dfwork/rust/adv && nice tar czf - l4-2/*.js l4-2/*.html l4-2/list.txt i6-2/*.js i6-2/*.html i6-2/list.txt' | tar xzf -
mkdir -p d2all; for t in ref.tgz ref2.tgz; do tar xzf $t -C d2all --strip-components 1; done; cp mn-1/index.html mn-1/frame.html mn-1/list.txt d2all/; ls d2all/*.js | wc -l
/usr/bin/lockf -k ../../../tmp-tools/win.lock bash winrun.sh mn-1 lz-2 l4-2 i6-2 d2all
for p in "mn-1 lz-2" "l4-2 i6-2"; do set -- $p; python3 cmp.py w/$1.txt w/$2.txt w/d2all.txt > w/c-$2.txt; tail -2 w/c-$2.txt | cut -c1-300; done
