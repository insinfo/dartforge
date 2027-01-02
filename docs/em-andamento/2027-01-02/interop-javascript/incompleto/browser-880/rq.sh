. target/tmp-macrust/ms/env.sh; cd target/tmp-macrust/h7/adv; mkdir -p rq-d
for n in rv_detail_named rv_type_named rv_type_plain rv_detail_plain rv_sheet_type rv_entries_typed rv_entries_type rv_sheet_dyn; do /usr/bin/python3 -I ../../../tmp-tools/quick.py dart compile js -O1 --no-source-maps wg/$n.dart -o rq-d/$n.js | tail -1; done
cp mn-1/index.html mn-1/frame.html rq-d/; (cd rq-d; ls *.js | sed 's/\.js$//' > list.txt)
bash push.sh rq-d; cat rq-d.txt
