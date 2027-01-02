#!/bin/bash
# c7.sh DIR LEVEL SDKLIB: the 880 programs by the published compiler $B7
. target/tmp-macrust/ms/env.sh
cd target/tmp-macrust/h7/adv; export O=$1 L=$2 S=$3 B=target/tmp-main/bin/$B7/dartforge-jsprod; export DARTFORGE_CACHE_DIR=$PWD/../j234/n/cache7; mkdir -p $O
one() { s=cells/$1.dart; [ -f $s ] || s=cells2/$1.dart; "$B" $s -o $O/$1.js -O$L --sdk $S > $O/$1.log 2>&1 || { rm -f "$O/$1.js"; echo "FAIL $1"; }; }
export -f one; one $(head -1 mn-1/list.txt); xargs -P 4 -I{} bash -c 'one {}' < mn-1/list.txt; cp mn-1/index.html mn-1/frame.html mn-1/list.txt $O/; ls $O/*.js | wc -l
