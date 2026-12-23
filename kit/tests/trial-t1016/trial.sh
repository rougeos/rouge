#!/bin/bash
# T1016's trial, never to land: the pictures' helper inside a real Flatpak on the stock platform.
# As root in the job's container.  trial.sh prepare | trial.sh run (as ci, in a session bus)
set -euo pipefail
cd /src/kit
W=/src/kit/target/t1016; EXT=com.rougeos.Platform.Kit; APP=org.example.PictureTrial; NONE=org.example.PictureWithout
arch=$(uname -m)
step() { echo; echo "== $* ($(date +%T))"; }

prepare() {
  step "the kernel and its sandbox parts"; uname -r; cat /sys/kernel/security/lsm 2>/dev/null || { mount -t securityfs none /sys/kernel/security && cat /sys/kernel/security/lsm; }; echo
  step "install"; dnf -q -y install flatpak dbus-daemon xdg-desktop-portal zstd python3-pillow >/dev/null 2>&1; flatpak --version; rpm -q xdg-desktop-portal
  mkdir -p "$W"; chown ci "$W"
}

files() {
  step "the helper, Node and the framework from the published image"
  python3 - "$W" <<'P'
import sys, subprocess
sys.path.insert(0, "tests/ci")
import image_fonts as i
i.KEEP = ("usr/libexec/rouge/picture", "usr/bin/node", "usr/lib/rouge/kit/")
i.DIGEST = "latest"
class Kept(tuple):
    pass
import tarfile
real = tarfile.TarFile.extract
def extract(self, m, *a, **k):
    try: real(self, m, *a, **k)
    except Exception as e: print("not taken:", m.name, type(e).__name__)
tarfile.TarFile.extract = extract
_arch = i.arch()
i.KEEP += tuple(f"usr/lib/{t}/libcares.so" for t in ("x86_64-linux-gnu", "aarch64-linux-gnu"))
i.pull(sys.argv[1])
P
  mkdir -p "$W/image" && zstd -dc "$W/image-fonts.tar.zst" | tar -x -C "$W/image"
  (cd "$W/image" && find . -type f | head -40)
  step "the platform"
  flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
  flatpak --user install -y --noninteractive --no-related flathub "org.freedesktop.Platform/$arch/26.08" >/dev/null
  flatpak --user info "org.freedesktop.Platform/$arch/26.08" | grep -i -E "commit|version" || true

  step "the extension and the apps"
  rm -rf "$W/ext" "$W/none" "$W/repo"
  for e in ext none; do
    mkdir -p "$W/$e/files/bin" "$W/$e/files/lib" "$W/$e/files/libexec/rouge"
    cp "$W/image/usr/bin/node" "$W/$e/files/bin/"; cp -L "$W"/image/usr/lib/*/libcares.so.2* "$W/$e/files/lib/"
    (cd "$W/$e/files/lib"; [ -e libcares.so.2 ] || mv libcares.so.2.* libcares.so.2)
    printf '[Runtime]\nname=%s\n' $EXT > "$W/$e/metadata"
  done
  cp -r "$W"/image/usr/libexec/rouge/picture* "$W/ext/files/libexec/rouge/"
  find "$W/ext/files/libexec" -type f | xargs ls -l
  flatpak build-export --runtime --files=files "$W/repo" "$W/ext" trial >/dev/null
  flatpak build-export --runtime --files=files "$W/repo" "$W/none" none >/dev/null
  node_modules=../node_modules/.bin
  for pair in "$APP trial" "$NONE none"; do
    set -- $pair; d=$W/$1; rm -rf "$d"; mkdir -p "$d/files/lib/kit" "$d/files/lib/app/test" "$d/files/lib/app/src" "$d/export"
    $node_modules/esbuild tests/trial-t1016/public.mjs --bundle --platform=node --format=esm --external:react --external:react/* --external:react-reconciler --external:react-reconciler/* "--external:bun:*" --log-level=error --outfile="$d/files/lib/app/public.mjs"
    mkdir -p "$d/files/lib/app/node_modules"; cp -rL ../node_modules/react ../node_modules/react-reconciler ../node_modules/scheduler "$d/files/lib/app/node_modules/"
    cp packages/pictures/test/realHelper.mjs "$d/files/lib/app/test/"; cp packages/pictures/src/helper.ts "$d/files/lib/app/src/"
    cp tests/trial-t1016/limits.mjs "$d/files/lib/app/test/"
    printf '#!/bin/sh\nexec sleep 60\n' > "$d/files/lib/app/goes-on"; printf '#!/bin/sh\ntrap "" TERM INT HUP\nwhile :; do sleep 1; done\n' > "$d/files/lib/app/stubborn"; chmod 755 "$d/files/lib/app/goes-on" "$d/files/lib/app/stubborn"
    echo '{"type":"module"}' > "$d/files/lib/app/package.json"
    # As `kit-react package` writes it: a window and the graphics card, and nothing else.
    printf '%s\n' "[Application]" "name=$1" "runtime=org.freedesktop.Platform/$arch/26.08" "sdk=org.freedesktop.Sdk/$arch/26.08" "command=sh" "" "[Context]" "sockets=wayland;" "devices=dri;" "" \
      "[Extension $EXT]" "directory=lib/kit" "version=$2" "add-ld-path=lib" "no-autodownload=false" "autodelete=false" > "$d/metadata"
    flatpak build-export "$W/repo" "$d" stable >/dev/null
  done
  flatpak --user remote-add --if-not-exists --no-gpg-verify trial "$W/repo"
  flatpak --user install -y --noninteractive trial $EXT//trial $EXT//none $APP $NONE >/dev/null
  flatpak --user list --columns=ref

  step "the pictures"
  mkdir -p "$W/pictures"; python3 - "$W/pictures" <<'P'
import os, random, sys
from PIL import Image, ImageFilter
random.seed(1); out = sys.argv[1]
small = Image.frombytes("RGB", (600, 400), random.Random(1).randbytes(600 * 400 * 3)).filter(ImageFilter.GaussianBlur(1))
small.resize((60, 40)).save(f"{out}/small.png")
for name, size in (("12mp", (4000, 3000)), ("24mp", (6000, 4000))):
    big = small.resize(size, Image.BICUBIC)
    big.save(f"{out}/{name}.jpg", quality=92)
one = small.resize((1200, 800))
one.save(f"{out}/one.png")
for ext in ("webp", "avif", "gif", "tiff", "bmp"):
    try: one.save(f"{out}/one.{ext}")
    except Exception as e: print("not made:", ext, e)
open(f"{out}/one.svg", "w").write('<svg xmlns="http://www.w3.org/2000/svg" width="60" height="40"><rect width="60" height="40" fill="#c83c28"/></svg>')
P
  ls -l "$W/pictures"
}

app() { # the app's Node on a script of its own; words before `--` are flatpak run's
  local opts=(); while [ "$1" != -- ]; do opts+=("$1"); shift; done; shift
  local id=$1; shift
  flatpak run --user --filesystem="$W/pictures:ro" "${opts[@]}" --command=/app/lib/kit/bin/node "$id" "$@"
}
helpers() { pgrep -c -f "libexec/rouge/picture" || true; }

run() {
  # XDG_RUNTIME_DIR and the bus are the caller's.
  P=$W/pictures; A=/app/lib/app
  step "what the app and a sandbox in it see"
  app -- $APP -e 'const fs=require("fs");console.log(fs.readFileSync("/.flatpak-info","utf8"));console.log(process.cwd(), process.version, fs.existsSync("/usr/bin/flatpak-spawn"))'
  sandboxes() { echo "bwrap processes: $(ps -eo stat,comm | awk '$2 ~ /^bwrap/ {n[substr($1,1,1)]++} END {for (k in n) printf "%s %d, ", k, n[k]; print ""}')(Z: ended, not yet collected)"; }
  if [ "${1:-}" = signals ]; then
    sandboxes
    app --env=TRIAL_RUN=1 -- $APP $A/test/limits.mjs environment || echo "exit $?"
    sandboxes
    for how in /app/lib/app/goes-on /app/lib/app/stubborn "/usr/bin/sleep 61"; do
      app -- $APP $A/test/limits.mjs signals "$P/small.png" "$how" || echo "exit $?"
      sandboxes; ps -eo pid,ppid,pgid,stat,args | grep -E "sleep 6[01]|goes-on|stubborn" | grep -v grep | cut -c1-170 || true
      pkill -KILL -f "goes-on|stubborn|sleep 6[01]" || true; sleep 1
    done
    return
  fi
  step "the real helper's checks"
  flatpak run --user --command=sh $APP -c "mkdir -p \$XDG_CACHE_HOME/w && /app/lib/kit/bin/node $A/test/realHelper.mjs /app/lib/kit/libexec/rouge/picture-helper \$XDG_CACHE_HOME/w --in-flatpak" || echo "exit $?"
  sleep 0.5; echo "helpers left: $(helpers)"
  step "what of the environment reaches the new sandbox"
  app --env=TRIAL_RUN=1 -- $APP $A/test/limits.mjs environment || echo "exit $?"
  step "a helper that goes on with its output closed, and one that no signal ends"
  for how in goes-on stubborn; do
    app -- $APP $A/test/limits.mjs hung "$P/small.png" /app/lib/app/$how || echo "exit $?"
    echo "$how: still there at the end: $(pgrep -c -f "/app/lib/app/$how" || true)"; sleep 2; echo "$how: 2 s later: $(pgrep -c -f "/app/lib/app/$how" || true), sandboxes: $(pgrep -c bwrap || true)"
    pkill -KILL -f "/app/lib/app/$how" || true; sleep 1
  done
  step "no descriptors left, in the app"
  flatpak run --user --filesystem="$P:ro" --command=sh $APP -c "ulimit -n 40; exec /app/lib/kit/bin/node $A/test/limits.mjs descriptors $P/small.png" || echo "exit $?"
  step "every kind, by the public calls"
  app -- $APP $A/public.mjs kinds "$P"/one.* "$P/12mp.jpg" || echo "exit $?"
  step "times"
  app -- $APP $A/public.mjs times "$P/small.png" "$P/12mp.jpg" "$P/24mp.jpg" || echo "exit $?"
  [ "${1:-}" = short ] && return
  step "canceled at every moment"
  (while :; do for p in $(pgrep -f "libexec/rouge/picture" || true); do echo "$(date +%s%3N) $p"; done; sleep 0.01; done) > "$W/seen" 2>/dev/null & watch=$!
  app -- $APP $A/public.mjs cancel "$P/24mp.jpg" > "$W/cancel" || echo "exit $?"
  kill $watch; wait $watch 2>/dev/null || true
  python3 - "$W" <<'Q'
import re, sys
w = sys.argv[1]
seen = [tuple(map(int, l.split())) for l in open(w + "/seen") if len(l.split()) == 2]
lines = [l.strip() for l in open(w + "/cancel") if l.startswith("cancel")]
late, took, kinds = [], [], {}
ends = [int(re.search(r"at (\d+)$", l)[1]) for l in lines]
for l, end in zip(lines, ends):
    kind, ms = re.search(r", (\w+) in ([\d.]+) ms", l).groups(); kinds[kind] = kinds.get(kind, 0) + 1; took.append(float(ms))
    after = [t - end for t, p in seen if end + 5 < t < end + 100]
    if after: late.append((l.split(",")[0], max(after)))
print("ms to the answer, by the moment it was ended:", took)
print("answers", kinds, "after", min(took), "to", max(took), "ms; helpers seen more than 5 ms after the answer:", late or "none")
Q
  echo "helpers left: $(helpers)"
  step "canceled at every moment, twice more"
  for i in 1 2; do app -- $APP $A/public.mjs cancel "$P/24mp.jpg" | sed 's/.* in \(.*\) ms.*/\1/' | sort -n | tail -3 | xargs echo "the three longest, ms:"; done
  sleep 1; echo "helpers left: $(helpers)"
  step "an app that dies as it reads"
  app -- $APP $A/public.mjs deaths "$P/24mp.jpg"
  sleep 2; echo "left: $(helpers)"; pgrep -a -f "libexec/rouge/picture" | cut -c1-200 || true
  for i in $(seq 20 60); do app -- $APP $A/public.mjs die "$P/24mp.jpg" $i 2>/dev/null >/dev/null || true; done
  sleep 2; echo "left after 41 whole apps died: $(helpers)"
  step "a file from the document portal, which the app may not open by its name"
  mkdir -p "$W/hidden"; cp "$P/12mp.jpg" "$W/hidden/one.jpg"
  flatpak run --user --file-forwarding --command=/app/lib/kit/bin/node $APP $A/public.mjs kinds @@ "$W/hidden/one.jpg" @@ || echo "exit $?"
  step "the extension without the helper"
  app -- $NONE $A/public.mjs kinds "$P/one.png" "$P/12mp.jpg" || echo "exit $?"
  step "an app that is told not to talk to the portal"
  app --no-talk-name=org.freedesktop.portal.Flatpak -- $APP $A/public.mjs kinds "$P/one.png" "$P/12mp.jpg" || echo "exit $?"
  step "a system without Flatpak's portal"
  sudo mv /usr/libexec/flatpak-portal /usr/libexec/flatpak-portal.away; pkill -f libexec/flatpak-portal || true; sleep 0.5
  app -- $APP $A/public.mjs kinds "$P/one.png" "$P/12mp.jpg" || echo "exit $?"
  sudo mv /usr/libexec/flatpak-portal.away /usr/libexec/flatpak-portal
}

case "$1" in
prepare) prepare ;;
files) files ;;
run) run "${2:-}" ;;
all)
  sudo bash "$0" prepare
  sudo install -d -m 700 -o ci /run/user/"$(id -u)"; export XDG_RUNTIME_DIR=/run/user/$(id -u)
  bash "$0" files
  dbus-run-session -- bash "$0" run "${2:-}" ;;
esac
