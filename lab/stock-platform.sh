#!/bin/bash
# Lab helper: our apps on the stock Freedesktop Platform from Flathub (tasks
# T1017, T245, T701), on a machine that runs our TEST or dev image, over SSH.
# Run from the Mac, with a base run that built the app repository:
#
#   lab/stock-platform.sh RUN_ID
#
# It installs the TEST app from a throwaway signed source into an account made
# for the test, its Platform from Flathub (about 500 MB to download), runs DL1's
# checks and Files' trial with a picture (os/tests/app-delivery-guest.py with
# --stock-platform, os/tests/stock-platform.py), and prints each check. The
# screen shows the throwaway account's desktop meanwhile. It refuses to start
# while a session runs.
#
# It leaves on the machine: nothing. At the end, also after a failure, the
# account is wiped, the two folders that were stood in for are unmounted, the
# test's server is stopped and /run/apprepo (in memory) is removed; a restart
# does the same if this is cut off, but for the account (`rouge-accounts wipe
# st...`). No other account should sign in while it runs: it would be given the
# test's source.
# Here: build/lab/results/stock-platform-RUN_ID-ARCH/ (evidence and pictures)
# and the downloaded repository in build/lab/stock-platform/.
#
# LAB_HOST, LAB_SSH_PORT, LAB_SSH_KEY and LAB_KNOWN_HOSTS as for lab/ssh.sh.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
ssh() { "$root/lab/ssh.sh" "$@"; }
die() { echo "lab/stock-platform.sh: $*" >&2; exit 1; }
run="${1:-}"
case "$run" in ''|*[!0-9]*) die "usage: lab/stock-platform.sh RUN_ID" ;; esac

arch=$(ssh uname -m) || die "no SSH"
ssh 'for p in rouge-session rouge-accounts flatpak ostree gpg cjpeg python3 zstd; do command -v $p >/dev/null || { echo "the image has no $p"; exit 1; }; done' || die "not an image this can run on"
ssh '! systemctl list-units --no-legend "rouge-session@*" | grep -q " running "' || die "a session is running"
ssh '! test -e /run/apprepo' || die "/run/apprepo is there: an earlier run was cut off (restart the machine, or remove it by hand)"

name="app-repo-$arch"
got="$root/build/lab/stock-platform/$run-$arch"
if [ ! -f "$got/$name.tar.zst" ]; then
  mkdir -p "$got"
  id=$(gh api "repos/rougeos/rouge/actions/runs/$run/artifacts?name=$name" --jq '.artifacts[0].id')
  [ -n "$id" ] && [ "$id" != null ] || die "run $run has no $name"
  gh api "repos/rougeos/rouge/actions/artifacts/$id/zip" > "$got/artifact.zip"
  unzip -oq "$got/artifact.zip" -d "$got"
  rm "$got/artifact.zip"
fi
out="$root/build/lab/results/stock-platform-$run-$arch"
mkdir -p "$out"

user=st$((RANDOM % 9000 + 1000))
password=st-$RANDOM$RANDOM$RANDOM
clean() {
  ssh "rouge-accounts signout $user >/dev/null 2>&1; rouge-accounts wipe $user >/dev/null 2>&1
       systemctl stop app-delivery-server.service 2>/dev/null; systemctl reset-failed app-delivery-server.service 2>/dev/null
       GNUPGHOME=/run/apprepo/work/gnupg gpgconf --kill all 2>/dev/null
       for d in /usr/share/ostree/trusted.gpg.d /usr/share/rouge/flatpak/sources; do ! mountpoint -q \$d || umount \$d; done
       rm -rf /run/apprepo" || echo "lab/stock-platform.sh: the machine was not cleaned (the header says what to undo)" >&2
}
trap clean EXIT

ssh 'mkdir -p /run/apprepo && zstd -d -c | tar -C /run/apprepo -xf -' < "$got/$name.tar.zst"
for f in os/tools/app-publish os/tools/app-catalogue os/tests/app-delivery-guest.py os/tests/app-data-apart.py os/tests/stock-platform.py kit/packages/pictures/src/helper.ts; do
  ssh "cat > /run/apprepo/$(basename "$f")" < "$root/$f"
done
ssh 'chmod 755 /run/apprepo/app-publish'

failed=0
phase() { # phase NAME ARGS...
  local title=$1; shift
  ssh "python3 -I /run/apprepo/app-delivery-guest.py $*" > "$out/$title.out" 2>&1 || true
  python3 -I - "$title" "$out/$title.out" <<'PY' || failed=1
import json, sys
title, path = sys.argv[1:]
try:
    r = json.loads(open(path, errors="replace").read().splitlines()[-1])
except (ValueError, IndexError):
    print(f"NOT OK: {title} gave no answer (see {path})")
    sys.exit(1)
open(path[:-4] + ".txt", "w").write(r["evidence"] + "\n")
for name, ok in r["checks"].items():
    print(f"{'ok' if ok else 'NOT OK'}: {name}")
sys.exit(not (r["checks"] and all(r["checks"].values())))
PY
}
step() { ssh "$1 >/run/apprepo/step.log 2>&1 || { tail -5 /run/apprepo/step.log; exit 1; }" || die "$2"; }

phase setup "setup /run/apprepo/repo /run/apprepo/app-publish --stock-platform"
[ "$failed" = 0 ] || die "the setup failed: $out/setup.txt"
step "NEWPASSWORD=$password rouge-accounts create $user --size 8G" "the account was not made"
step "PASSWORD=$password rouge-accounts signin $user" "no sign-in"
step "rouge-session start $user" "no session"
phase install "install $user"
phase trial "trial $user"
ssh "cat /run/apprepo/work/files-trial.png 2>/dev/null" > "$out/files-trial.png" || rm -f "$out/files-trial.png"
echo "evidence: $out"
exit "$failed"
