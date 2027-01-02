# The pattern tables (1335 + 430 cells) and case 1398 with the binary of main that has FE168
cd "$(dirname "$0")/.."; B=e1afee684; for i in $(seq 1 1400); do [ -x ../../tmp-main/bin/$B/dartforge ] && [ -x ../../tmp-main/bin/$B/dartforge-jsprod ] && break; sleep 30; done; sleep 30; [ -x ../../tmp-main/bin/$B/dartforge ] || { echo none; exit 1; }
echo "== JS"; QUICK_MAX=5000 /usr/bin/python3 -I ../../tmp-tools/quick.py bash run.sh $B P1 P2 C1398
echo "== native"; QUICK_MAX=5000 /usr/bin/python3 -I ../../tmp-tools/quick.py bash nat2.sh $B P1 P2 C1398
