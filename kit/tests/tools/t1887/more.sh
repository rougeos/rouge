# T1887, a trial, run from kit/ after red.sh: the runtime's loader, where the resident memory the
# repair costs sits, and whether any program starts while a slow driver is being set up.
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
git checkout -q HEAD -- crates packages/cli
build fix
bash packages/components/test/behaviour.sh --only graphics-drivers >$w/part.log 2>&1; echo "part fix: exit $?"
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
   && { for try in 1 2 3 4; do o pull --subpath=/files/lib/x86_64-linux-gnu flathub $ref && break; sleep 30; done; } && o checkout -U --subpath=/files/lib/x86_64-linux-gnu flathub:$ref $w/rt; then
  ls $w/rt/libvulkan.so.1*; probe "the runtime's loader" $w/rt/ld-linux-x86-64.so.2 --library-path $w/rt
else echo "UNJUDGED the runtime's loader: not fetched"; fi

(cd apps/demo && timeout 120 node ../../packages/cli/node/cli.mjs build --entry src/main.tsx --out dist/app.mjs --css src/app.css >/dev/null 2>&1)
eval "$(tests/lib/session.sh start 1)"
echo "=== memory on the GPU"
python3 tests/tools/t1887/maps.py $w
echo "=== programs started while a slow driver is being set up"
cat > $w/slow.sed <<'SED'
s|^#include <unistd.h>|#include <unistd.h>\n#include <time.h>\nstatic volatile int building, during;|
s|^static void before_fork(void) {|static void before_fork(void) {\n  if (building) { during++; return; }|
s|  pthread_atfork(before_fork, 0, 0);|  building = 1;\n  pthread_atfork(before_fork, 0, 0);\n  struct timespec slow = {0, 300 * 1000 * 1000}, at;\n  clock_gettime(CLOCK_REALTIME, \&at);\n  fprintf(stderr, "slow: begins %lld\\n", at.tv_sec * 1000LL + at.tv_nsec / 1000000);\n  nanosleep(\&slow, 0);\n  building = 0;\n  fprintf(stderr, "slow: %d forks while it was set up\\n", during);|
SED
sed -f $w/slow.sed tests/tools/refusing-driver.c > $w/slow.c
gcc -shared -fPIC -Wall -o target/addon/kit-refusing-driver.so $w/slow.c || echo "FAIL the slow driver did not compile"
for i in $(seq 1 5); do python3 - $w <<'PY'
import os, subprocess, sys, tempfile, time
out = tempfile.TemporaryFile("w+")
env = dict(os.environ, VK_ADD_DRIVER_FILES=f"{sys.argv[1]}/refusing.json", KIT_NEW_INSTANCE="test", RUNE_CPU_FIRST="off")
app = subprocess.Popen(["node", os.path.abspath("packages/cli/node/cli.mjs"), "start", "--bundle", "dist/spawns.mjs"], cwd="packages/components/test/app", env=env, stdout=out, stderr=subprocess.STDOUT)
time.sleep(8); app.terminate(); app.wait(20); out.seek(0)
print(" | ".join(l[:150] for l in out.read().splitlines() if l.startswith("slow:") or '"first-frame"' in l or '"spawned"' in l) or "nothing matched: " + out.seek(0) .__str__() + out.read()[-600:].replace(chr(10), " / "))
PY
done
tests/lib/session.sh stop >/dev/null 2>&1
