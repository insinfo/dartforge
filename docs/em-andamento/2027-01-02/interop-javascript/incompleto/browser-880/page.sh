# page.sh DIRECTORY: the programs of its list.txt in Chrome 103. No cache: no-store, and a profile of this run;
# the server's log of each .js (name, bytes sent) goes to DIRECTORY.served
. "$HOME/dfwork/rust/env.sh"; cd $R/adv || exit 1; o=$1; rm -f "${o:?}.txt" "${o:?}.served"
sed 's/Timer(40, late)/Timer(900, late)/; s/in 40 s/in 900 s/' ../kinds/serve1.py > serve.py
python2.7 - <<'P'
t = open('serve.py').read()
a = "    def log_message(self, *a): pass\n"
assert t.count(a) == 1
t = t.replace(a, a + """    def end_headers(self):
        self.send_header('Cache-Control', 'no-store')
        SimpleHTTPServer.SimpleHTTPRequestHandler.end_headers(self)
    def log_request(self, code='-', size='-'):
        p = self.path.split('?')[0].lstrip('/')
        if p.endswith('.js') and os.path.exists(p): open(sys.argv[3], 'a').write('%s %s %d\\n' % (code, p, os.path.getsize(p)))
""")
open('serve.py', 'w').write(t)
P
p=$R/adv/profile.$o.$$; mkdir "$p"
(cd $o && exec python2.7 ../serve.py 8790 ../$o.txt ../$o.served) & S=$!; sleep 1
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless --disable-gpu --no-first-run --no-default-browser-check --use-mock-keychain --disable-background-networking --remote-debugging-port=0 --user-data-dir="$p" "http://127.0.0.1:8790/index.html" > /dev/null 2>&1 & C=$!
wait $S; kill $C 2>/dev/null; wait $C 2>/dev/null; sleep 1; rm -rf "$R/adv/profile.${o:?}.$$"
grep -c "^## " $o.txt; grep -c "NO END\|^ERROR\|^REJECTION" $o.txt; echo "served $(grep -c '^200 ' $o.served)"; true
