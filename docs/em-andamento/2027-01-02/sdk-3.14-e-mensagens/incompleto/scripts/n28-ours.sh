# ours.sh BIN K N: our verdict of the programs p/* with number K mod N, with --emit nothing else: o/NAME.{v,txt}
cd /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-sdk314; . ./env.sh; cd out/n28; mkdir -p o; i=0
for f in p/*.dart; do i=$((i+1)); [ $((i % $3)) = $2 ] || continue; n=$(basename $f .dart); $1 compile-js $f -o o/$n.d --sdk $D36/lib > o/$n.txt 2>&1 && echo ok > o/$n.v || echo refused > o/$n.v; rm -rf o/$n.d; done
