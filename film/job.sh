# The film's job (T107; a film branch only). In the job's container, from kit/.
set -uo pipefail
KIT_DIR=$PWD; T=$(cd .. && pwd); D=$T/build/compositor-libs
mkdir -p "$D/rpms" "$D/root" "$KIT_JOB_FILES"
dnf download -q --setopt=cachedir="$D/cache" --destdir "$D/rpms" libseat-devel libseat systemd-devel libinput-devel libinput mesa-libgbm-devel mesa-libgbm libdrm-devel libevdev mtdev libwacom libgudev >/dev/null || exit 1
cd "$D/root" || exit 1
for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
for l in usr/lib64/*.so*; do
  if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi
done
sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null
export PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig LIBRARY_PATH=$D/root/usr/lib64 LD_LIBRARY_PATH=$D/root/usr/lib64
if [ "${KIT_BUILT:-}" != yes ]; then
  echo "no built modules: building them"
  cd "$KIT_DIR" || exit 1
  eval "$(tests/lib/session.sh start 2)"
  KIT_ADDON_FEATURES=test-hooks crates/node-host/build-addon.sh > "$KIT_JOB_FILES/addon.log" 2>&1 || { tail -40 "$KIT_JOB_FILES/addon.log"; exit 1; }
fi
cd "$T/desktop/compositor" || exit 1
mkdir -p "$T/build"
cargo build -q --locked --profile checked --features test-hooks --bin rouge-compositor > "$T/build/comp.log" 2>&1 || { grep -E '^error' -A 20 "$T/build/comp.log" | head -100; exit 1; }
export KIT_COMPOSITOR=$T/desktop/compositor/target/checked/rouge-compositor
test -x "$KIT_COMPOSITOR" || { echo "no compositor"; exit 1; }
for app in desktop/apps/shell desktop/apps/shell-painter apps/files apps/notes apps/settings; do
  (cd "$T/$app" && node "$KIT_DIR/packages/cli/node/cli.mjs" build $(python3 -c 'import json,shlex,sys; print(" ".join(shlex.split(json.load(open("package.json"))["scripts"]["build"])[2:]))') > "$KIT_JOB_FILES/build-$(basename $app).log" 2>&1) || { echo "build failed: $app"; tail -30 "$KIT_JOB_FILES/build-$(basename $app).log"; exit 1; }
done
(cd "$T/apps/app-store" && node "$KIT_DIR/packages/cli/node/cli.mjs" build --entry src/film.tsx --out dist/film.mjs --css src/app.css > "$KIT_JOB_FILES/build-store.log" 2>&1) || { tail -30 "$KIT_JOB_FILES/build-store.log"; exit 1; }
cd "$T" || exit 1
python3 film/film.py ${FILM_ARGS:-} 2>&1 | tail -60
du -sh "$KIT_JOB_FILES"
