# rebase.sh SHA N: puts the series on the commit SHA, with the tag baseN.
set -e
H=/Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-hunt; cd $H/spec
export GIT_EDITOR=true GIT_CONFIG_COUNT=2 GIT_CONFIG_KEY_0=user.name GIT_CONFIG_VALUE_0=x GIT_CONFIG_KEY_1=user.email GIT_CONFIG_VALUE_1=x@invalid
S=$(git -C $H/../.. rev-parse $1); N=$2; O=base$((N-1)); OS=$(git rev-parse $O)
git fetch -q --no-tags /Volumes/ssd_dock/MyRustProjects/dartforge $S
git tag -f base$N $S >/dev/null; git tag -f before-base$N af >/dev/null
sed -i '' "s/$O/base$N/g" ../series-run.sh ../rows.py ../regen.sh ../alone.py; sed -i '' "s/$O/base$N/g" ../names.sh
for f in ../fichas/*.md; do case $f in *.astra*|*.sonnet*|*.neon*|*.helium*|*.sol*|*.v[0-9]*) ;; *) /usr/bin/perl -pi -e 's/^(Base: `main` )[0-9a-f]+ \(local\)/${1}'${S:0:10}' (local)/' $f;; esac; done
GIT_SEQUENCE_EDITOR="/usr/bin/python3 -I ../series.py" git rebase -i --onto base$N $O af 2>&1 | grep -v "^Rebasing\|Auto" | tail -12
git status --short | grep -v "^[AM] " || true
test -d .git/rebase-merge && exit 0; python3 ../dedup.py; git commit -qam "fixup! X-upstream" || true
