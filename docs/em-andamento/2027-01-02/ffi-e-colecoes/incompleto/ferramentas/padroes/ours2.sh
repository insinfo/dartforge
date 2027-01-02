. ../env.sh; export DARTFORGE_CACHE_DIR=$PWD/cache
perl -e 'alarm 120; exec @ARGV' ../../tmp-main/bin/bc56af415/dartforge-jsprod pat/p2.dart -O1 -o o/p2.js > pat/ours.out2 2>&1; echo "exit $?"; rm -f o/p2.js*
