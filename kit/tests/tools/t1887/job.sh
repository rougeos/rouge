#!/bin/bash
# T1887: builds what the image runs for Tasks and the demo (module as kit/node-host.bst, but with
# its symbols), proves that a signal gives a readable stack, then starts both again and again.
# Argument: the lane (idle, two-busy, four-busy, perturb, cold, no-git, crowd, stress-gc). Run from kit/.
set -euo pipefail
lane=$1
here=$PWD/tests/tools/t1887
src=$(git rev-parse --show-toplevel)
w=/tmp/t1887; rm -rf $w; mkdir -p $w/crashes $w/apps $KIT_JOB_FILES

# gdb, unpacked without root.
mkdir -p $w/rpms $w/gdb
dnf download -q --resolve --setopt=cachedir=$w/dnf --destdir $w/rpms gdb-headless >/dev/null
(cd $w/gdb && for r in $w/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done)
# Fedora's gdb-headless has the program in usr/libexec; usr/bin/gdb is another package's wrapper.
gdb=$(find $w/gdb/usr/libexec $w/gdb/usr/bin -maxdepth 1 -name gdb -type f 2>/dev/null | head -1)
ln -s "$gdb" $w/gdb/run
LD_LIBRARY_PATH=$w/gdb/usr/lib64 $w/gdb/run --data-directory=$w/gdb/usr/share/gdb --version >$w/gdb.version
head -1 $w/gdb.version

gcc -shared -fPIC -O2 -Wall -o $w/onsegv.so $here/onsegv.c -ldl
install -m755 $here/dump.sh $w/dump.sh

# The module: the image's features; only the symbols are kept, which changes no code.
CARGO_PROFILE_RELEASE_STRIP=false cargo build --release --locked -p kit-node-host --no-default-features --features hunspell
install -m755 target/release/libkit_node_host.so $w/kit_node_host.node

comp=$PWD/target/compositor/rouge-compositor
if [ ! -x $comp ]; then
  echo "no built compositor: building it"
  D=$src/build/compositor-libs; mkdir -p $D/rpms $D/root
  dnf download -q --setopt=cachedir=$D/cache --destdir $D/rpms libseat-devel libseat systemd-devel libinput-devel libinput \
    mesa-libgbm-devel mesa-libgbm libdrm-devel libevdev mtdev libwacom libgudev >/dev/null
  (cd $D/root && for r in $D/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
   for l in usr/lib64/*.so*; do if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi; done
   sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" \
     usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null || true)
  (cd $src/desktop/compositor && PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig \
    LIBRARY_PATH=$D/root/usr/lib64 cargo build --release --locked && install -Dm755 target/release/rouge-compositor $comp)
  export T1887_COMPOSITOR_LIBS=$D/root/usr/lib64
fi

# The launcher in one file and the apps built, as kit/launcher.bst and kit/play.bst do.
esbuild=$(find $src/node_modules -path '*/@esbuild/linux-*/bin/esbuild' | head -1)
"$esbuild" packages/cli/node/cli.mjs --bundle --platform=node --format=esm --target=es2023 \
  --external:./build.mjs --log-level=warning --outfile=$w/kit-react.mjs
for a in tasks demo; do
  (cd apps/$a && node ../../packages/cli/node/cli.mjs build --entry src/main.tsx --out dist/app.mjs --css src/app.css)
  install -Dm644 apps/$a/package.json $w/apps/$a/package.json
  install -Dm644 apps/$a/dist/app.mjs $w/apps/$a/dist/app.mjs
done
mkdir -p $w/dev/tasks-sample; find apps/tasks/fixture -maxdepth 1 -type f -exec cp {} $w/dev/tasks-sample/ \;; chmod -R a-w $w/dev
ls -la $w/kit_node_host.node $comp

code=0
python3 $here/loop.py --work $w --compositor $comp --lane $lane --minutes ${T1887_MINUTES:-28} || code=$?
cp -r $w/crashes $KIT_JOB_FILES/ 2>/dev/null || true
cp $w/summary.txt $KIT_JOB_FILES/ 2>/dev/null || true
exit $code
