#!/bin/bash
# winrun.sh DIR...: the directories here, in the Chrome of the Windows machine, answers to w/DIR.txt (run under win.lock)
cd target/tmp-macrust/h7/adv; mkdir -p w
ssh $WINDOWS 'if not exist E:\Temp\dfwork\adv mkdir E:\Temp\dfwork\adv'; scp -q wn/winpage.py $WINDOWS:E:/Temp/dfwork/adv/
for d in "$@"; do COPYFILE_DISABLE=1 tar --no-xattrs --no-mac-metadata -czf wn/$d.tgz $d/*.js $d/*.html $d/list.txt && scp -q wn/$d.tgz $WINDOWS:E:/Temp/dfwork/adv/ && ssh $WINDOWS "cd /d E:\\Temp\\dfwork\\adv && tar xzf $d.tgz && del $d.tgz"; done
ssh $WINDOWS "cd /d E:\\Temp\\dfwork\\adv && python -I winpage.py $*"
for d in "$@"; do scp -q "$WINDOWS:E:/Temp/dfwork/adv/$d.txt" "$WINDOWS:E:/Temp/dfwork/adv/$d.served" w/; echo "$d $(grep -c '^## ' w/$d.txt) programs, $(grep -c '^200 ' w/$d.served) served, $(awk '{print $2,$3}' w/$d.served | while read f n; do [ "$(stat -f %z "$d/$f")" = "$n" ] || echo x; done | wc -l) wrong"; done
ssh $WINDOWS 'rmdir /s /q E:\Temp\dfwork\adv'
