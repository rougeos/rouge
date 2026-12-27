# T1887, a trial, run from kit/: the check against the framework without the repair and then with
# it, both built here, then the loaders, the start times and the slow constructor.
set -u
before=$1 repeats=${REPEATS:-10} w=/tmp/t1887; mkdir -p $w
build() { KIT_ADDON_FEATURES=test-hooks crates/node-host/build-addon.sh >$w/addon.log 2>&1 && cargo build --release -p vinput >>$w/addon.log 2>&1 || { tail -30 $w/addon.log; echo "FAIL build $1"; exit 1; }; cp target/addon/kit_node_host.node $w/$1.node; }
check() {
  eval "$(tests/lib/session.sh start 1)"
  red=0
  for i in $(seq 1 $repeats); do python3 packages/components/test/graphics_drivers.py > $w/gd.log 2>&1; n=$?; [ $n = 0 ] || red=$((red+1)); echo "$1 repeat $i: $n failed"; [ $i = 1 ] && cut -c1-600 $w/gd.log; done
  tests/lib/session.sh stop
  echo "COUNT $1: red in $red of $repeats"
}
git fetch -q --depth 1 origin $before || exit 1
git checkout -q $before -- crates packages/cli
build main
git checkout -q HEAD -- crates packages/cli
# The part itself, which also builds the driver and the app.
cp $w/main.node target/addon/kit_node_host.node
bash packages/components/test/behaviour.sh --only graphics-drivers; echo "part main: exit $?"
check main
build fix
bash packages/components/test/behaviour.sh --only graphics-drivers; echo "part fix: exit $?"
check fix

echo "=== loaders"
gcc -O2 -o $w/probe tests/tools/t1887/probe.c -ldl
printf '{"file_format_version":"1.0.0","ICD":{"library_path":"%s","api_version":"1.3.0"}}' $PWD/target/addon/kit-refusing-driver.so > $w/refusing.json
probe() { for s in without switch; do echo "$1, $s: closed $(VK_ADD_DRIVER_FILES=$w/refusing.json "${@:2}" $w/probe $s 2>&1 | grep -c 'refusing-driver: closed') times in 3 questions"; done; }
ls /usr/lib64/libvulkan.so.1.*; probe "the container's loader" env
# The loader of the runtime a Flatpak app of ours gets (package.mjs), which freedesktop-sdk builds as the image's.
mkdir -p $w/rpms $w/ost; dnf download -q --resolve --setopt=cachedir=$w/dnf --destdir $w/rpms ostree ostree-libs composefs-libs >/dev/null 2>&1
(cd $w/ost && for r in $w/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done)
o() { LD_LIBRARY_PATH=$w/ost/usr/lib64 $w/ost/usr/bin/ostree --repo=$w/repo "$@"; }
ref=runtime/org.freedesktop.Platform/x86_64/26.08
if o init --mode=bare-user-only && o remote add --no-gpg-verify flathub https://dl.flathub.org/repo/ \
   && o pull -q --subpath=/files/lib/x86_64-linux-gnu flathub $ref && o checkout -U --subpath=/files/lib/x86_64-linux-gnu flathub:$ref $w/rt; then
  ls $w/rt/libvulkan.so.1*; probe "the runtime's loader" $w/rt/ld-linux-x86-64.so.2 --library-path $w/rt
else echo "UNJUDGED the runtime's loader: not fetched"; fi

echo "=== start: first frame and resident memory"
(cd apps/demo && timeout 120 node ../../packages/cli/node/cli.mjs build --entry src/main.tsx --out dist/app.mjs --css src/app.css >/dev/null 2>&1)
eval "$(tests/lib/session.sh start 1)"
python3 tests/tools/t1887/starts.py $w ${STARTS:-20}
echo "=== a driver that is slow to set itself up (registers its handler, then 300 ms)"
sed 's|  pthread_atfork(before_fork, 0, 0);|  volatile char *ready = page;\n  page = 0;\n  pthread_atfork(before_fork, 0, 0);\n  struct timespec slow = {0, 300 * 1000 * 1000};\n  nanosleep(\&slow, 0);\n  page = ready;|' tests/tools/refusing-driver.c > $w/slow.c
gcc -shared -fPIC -o target/addon/kit-refusing-driver.so $w/slow.c
check slow-constructor
tests/lib/session.sh stop >/dev/null 2>&1
