"""mem.py LIMIT_GB LABEL COMMAND...: the largest memory of the processes of a command, alone and added up. Ends it above the limit."""
import collections, os, signal, subprocess, sys, time
limit, label = float(sys.argv[1]) * (1 << 30), sys.argv[2]
start = time.time(); page = os.sysconf("SC_PAGE_SIZE")
p = subprocess.Popen(sys.argv[3:], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, start_new_session=True)
top, most, why = collections.Counter(), 0, ""
while p.poll() is None:
    total = 0
    for d in os.listdir("/proc"):
        if d.isdigit():
            try:
                stat = open(f"/proc/{d}/stat").read()
                name, rest = stat[stat.index("(") + 1:stat.rindex(")")], stat[stat.rindex(")") + 2:].split()
                if int(rest[2]) != p.pid: continue
                size = int(open(f"/proc/{d}/statm").read().split()[1]) * page
            except (OSError, ValueError): continue
            total += size; top[name] = max(top[name], size)
    most = max(most, total)
    if total > limit:
        why = " ENDED ABOVE THE LIMIT"; os.killpg(p.pid, signal.SIGKILL); p.wait(); break
    time.sleep(.1)
err = p.stderr.read().decode("utf8", "replace").strip()
print(f"MEM {label} total={most >> 20}MB", *(f"{n}={v >> 20}MB" for n, v in top.most_common(2)), f"time={time.time() - start:.0f}s code={p.returncode}{why}", err[-200:].replace("\n", " ") if p.returncode and not why else "", flush=True)
