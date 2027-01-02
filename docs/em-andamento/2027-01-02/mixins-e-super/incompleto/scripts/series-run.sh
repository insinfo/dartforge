# Folds the fixups, writes the lines of the pending table again and the diffs.
H=/Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-hunt; cd $H/spec || exit 1
export GIT_EDITOR=true GIT_CONFIG_COUNT=2 GIT_CONFIG_KEY_0=user.name GIT_CONFIG_VALUE_0=x GIT_CONFIG_KEY_1=user.email GIT_CONFIG_VALUE_1=x@invalid
git tag -f before-x >/dev/null
GIT_SEQUENCE_EDITOR="/usr/bin/python3 -I $H/series.py" git rebase -q -i base44 || exit 1
git checkout before-x -- docs/PENDENCIAS.md; git diff --cached --quiet || git commit -q --amend --no-edit
git diff --stat before-x | cat
/usr/bin/python3 -I ../rows.py; cd ..; bash regen.sh; bash withdiff.sh > /dev/null
