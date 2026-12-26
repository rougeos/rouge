# T1582, the hosted job: the compositor built as it is and with every library call timed, the
# timing checked (check.py), the trial itself run once, and the pack made. Run from kit/.
set -eo pipefail
T=$(git rev-parse --show-toplevel); D=$T/build/compositor-libs
mkdir -p "$D/rpms" "$D/root"
[ -n "$(ls "$D/rpms")" ] || dnf download -q --setopt=cachedir="$D/cache" --destdir "$D/rpms" \
  libseat-devel libseat systemd-devel libinput-devel libinput mesa-libgbm-devel mesa-libgbm \
  libdrm-devel libevdev mtdev libwacom libgudev >/dev/null
if [ ! -e "$D/root/done" ]; then
  cd "$D/root"
  for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
  # A library link the packages leave dangling points at the copy in the image.
  for l in usr/lib64/*.so*; do
    if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi
  done
  sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" \
    usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null || true
  touch done; cd "$T"
fi
export PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig
export LIBRARY_PATH=$D/root/usr/lib64 LD_LIBRARY_PATH=$D/root/usr/lib64
C=$T/desktop/compositor; W=$T/build/t1582; cd "$C"
CARGO_TARGET_DIR=$W/plain cargo build --locked --release --bins --examples 2>&1 | grep -E '^(warning|error)|Finished'
src=$(cargo metadata --format-version 1 --locked | python3 -c 'import json,os,sys; print(next(os.path.dirname(p["manifest_path"]) for p in json.load(sys.stdin)["packages"] if p["name"]=="smithay"))')
python3 -I test/calls/patch.py "$src" "$T"
CARGO_TARGET_DIR=$W/probed cargo build --release --bins --examples >"$W/probed.log" 2>&1 || { grep -vE '^ *(Compiling|Downloaded)' "$W/probed.log" | tail -60; exit 1; }
grep -E '^(warning|error)|probe:|Finished|^ *-->' "$W/probed.log"
P=$W/pack; S=$P/calls; rm -rf "${P:?}"; mkdir -p "$S/compositor/test/calls" "$S/compositor/target/release/examples"
cp test/{blur-trial,headless-check}.py "$S/compositor/test/"
cp test/calls/run.py "$S/compositor/test/calls/"
cp "$W/probed/release/rouge-compositor" "$S/compositor/target/release/"
cp "$W"/probed/release/examples/{test-client,probe-client} "$S/compositor/target/release/examples/"
strip "$S/compositor/target/release/rouge-compositor" "$S"/compositor/target/release/examples/*
git -C "$T" rev-parse HEAD >"$S/commit"
cat >"$S/run.sh" <<'R'
#!/bin/bash
# T1582: every call to the graphics library timed, headless compositors of this pack's own: no
# screen, no session and no setting is touched, no root, nothing installed. Under four minutes.
# Everything it writes is in out/, beside this. It is not to be made public.
cd "$(dirname "$0")" || exit
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
# With no session there may be none: one of our own, taken away at the end.
if [ ! -w "$XDG_RUNTIME_DIR" ]; then XDG_RUNTIME_DIR=$(mktemp -d /var/tmp/calls.XXXXXX); trap 'rm -rf "${XDG_RUNTIME_DIR:?}"' EXIT; fi
T=$PWD/compositor/target/release
"$T/rouge-compositor" --help >/dev/null 2>start.txt; [ $? -lt 126 ] || { echo "the pack's compositor does not start here:"; cat start.txt; exit 1; }
python3 -I compositor/test/calls/run.py --target "$T" --commit "$(cat commit)" "$@"
code=$?; echo "exit $code; send back out/"; exit $code
R
chmod +x "$S/run.sh"
tar -czf "$KIT_JOB_FILES/calls-$(uname -m).tar.gz" -C "$P" calls; ls -l "$KIT_JOB_FILES"
echo "== the newest C library asked for"
for f in "$S"/compositor/target/release/rouge-compositor "$S"/compositor/target/release/examples/*; do echo "$(basename "$f") $(objdump -T "$f" | grep -oE 'GLIBC_[0-9.]+' | sort -Vu | tail -1)"; done
export RUNE_CPU_FIRST=off
echo "== the check"
cd "$W" && rm -rf check && mkdir check && cd check
python3 -I "$C/test/calls/check.py" --plain "$W/plain/release" --probed "$W/probed/release" 2>&1 | cut -c1-200 && checked=0 || checked=1
cp -r "$W/check/out" "$KIT_JOB_FILES/check-out" || true
echo "== the pack tried here, away from the checkout"
rm -rf /var/tmp/try && mkdir -p /var/tmp/try && tar -xzf "$KIT_JOB_FILES/calls-$(uname -m).tar.gz" -C /var/tmp/try
unset XDG_RUNTIME_DIR
/var/tmp/try/calls/run.sh 2>&1 | cut -c1-220 && tried=0 || tried=1
cp -r /var/tmp/try/calls/out "$KIT_JOB_FILES/out" || true
echo "CHECK: exit $checked; PACK TRIED: exit $tried"
exit $(( checked + tried ))
