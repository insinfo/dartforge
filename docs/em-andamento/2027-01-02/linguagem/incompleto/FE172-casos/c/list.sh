# verdicts of the front end of a list of one-line programs: list.sh FILE VERSION
cd /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/fe172/c
n=0; while IFS= read -r line; do n=$((n+1)); [ -z "$line" ] && continue
printf '%s\n' "$line" | sed 's/ @@ /\
/g' > z$n.dart
r=$(LINES_MAX=6 perl -e 'alarm 90; exec @ARGV' bash /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-lang/scripts/ddc.sh $PWD/z$n.dart $2 2>&1 | grep -E 'Error' | sed "s/^.*z$n.dart//" | cut -c1-110)
echo "[$n] $line" | cut -c1-170; printf '%s\n' "$r" | sed 's/^/      /'; done < $1
rm -f z*.dart
