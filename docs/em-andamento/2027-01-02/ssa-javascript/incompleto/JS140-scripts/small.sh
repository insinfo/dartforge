for k in value mine ready own; do for t in r w_abD; do f=${t%%_*}_$k; [ $t = w_abD ] && f=w_${k}_abD; printf "%s " $f; gzip -9c $f.js | wc -c; done; done
