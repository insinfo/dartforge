# The whole corpus in production: every asynchronous program goes through the new turn of the microtasks.
export DARTFORGE_BIN=$PWD/target/release/dartforge
./target/release/dartforge-differential --production --level 2 --jobs 4 --quiet > /tmp/r/whole2.txt 2> /tmp/r/whole2.progress.txt || bad=1
echo "== whole corpus -O2"; grep -E '^(DartForge |FAIL|PROD!|DEV!|DARTFAIL|ORACLE!|MARKER)|DDC≠VM' /tmp/r/whole2.txt | cut -c1-300
