# T2786 trial. From kit/: N starts each of Files with 81's or main's app (apps/files/src) and
# 81's or main's kit (kit/packages), in turn, all with 81's native module.
set -e
[ -f target/addon/kit_node_host.node ] || bash crates/node-host/build-addon.sh >/tmp/addon.log 2>&1
build() { (cd ../apps/files && timeout 300 "$OLDPWD/../tools/yarn" run build >/dev/null) ; }
node packages/cli/node/fonts.mjs check "trial"
git fetch -q --depth 1 origin main
git -C .. show FETCH_HEAD --no-patch --format='main is %h %s'
main=$(git rev-parse FETCH_HEAD)
made=""
for v in app81-kit81 appmain-kit81 app81-kitmain appmain-kitmain; do
  git -C .. checkout -q HEAD -- apps/files/src kit/packages
  case $v in appmain-*) git -C .. checkout -q $main -- apps/files/src ;; esac
  case $v in *-kitmain) git -C .. checkout -q $main -- kit/packages ;; esac
  build; cp ../apps/files/dist/app.mjs ../apps/files/dist/$v.mjs
  made="$made $v=$PWD/../apps/files/dist/$v.mjs"
done
git -C .. checkout -q HEAD -- apps/files/src kit/packages
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
TRIAL_KIT=$PWD timeout 900 python3 tests/t2786-trial/measure.py "$1" $made
