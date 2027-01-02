# series.sh DIR ROUNDS [PRELUDE]: one short series; DIR:chrome in Chrome, DIR:node in node
cd "$(dirname "$0")"; . ../env.sh; d=${1%:*}; k=${1#*:}
if [ $k = chrome ]; then perl -e 'alarm 900; exec @ARGV' $NODE chrome.mjs $d $2 $d.chrome.jsonl $3; else perl -e 'alarm 900; exec @ARGV' /usr/bin/python3 run.py $d $2 $d.jsonl; fi
