# T2786 trial. From kit/: N starts each of Files as it is here (81) and as main has it, in turn.
set -e
[ -f target/addon/kit_node_host.node ] || bash crates/node-host/build-addon.sh >/tmp/addon.log 2>&1
build() { (cd ../apps/files && timeout 300 "$OLDPWD/../tools/yarn" run build >/dev/null) ; }
node packages/cli/node/fonts.mjs check "trial"
build; cp ../apps/files/dist/app.mjs /tmp/files-81.mjs
git fetch -q --depth 1 origin main
git -C .. show FETCH_HEAD --no-patch --format='main is %h %s'
git -C .. checkout -q FETCH_HEAD -- apps/files/src kit/packages
build; cp ../apps/files/dist/app.mjs ../apps/files/dist/app-main.mjs
git -C .. checkout -q HEAD -- apps/files/src kit/packages
cp /tmp/files-81.mjs ../apps/files/dist/app.mjs
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
TRIAL_KIT=$PWD timeout 900 python3 tests/t2786-trial/measure.py "$1" 81=$PWD/../apps/files/dist/app.mjs main=$PWD/../apps/files/dist/app-main.mjs
