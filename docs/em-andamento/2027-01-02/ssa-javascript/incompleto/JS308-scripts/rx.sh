for e in jsc sm140.0 chrome node v16.20.2; do /usr/bin/python3 -I $R/target/tmp-tools/quick.py /bin/bash $W/out/modp/pw.sh "$e" "u x d" 2 > $W/out/modp/rx-$e.txt 2>&1; done
