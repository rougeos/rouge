#!/usr/bin/env bash
# Guest, step 1 (second half): bend an active homed home into the D25 layout and
# see whether homed fights it.
#   01b-layout.sh make USER       subvolumes apps/ config/ user/, root-owned 0755 root
#   01b-layout.sh rofs USER       defense in depth: home mount read-only, the three rw on top
#   01b-layout.sh cycle USER PW   deactivate + activate; record what homed changed
set -uo pipefail
OUT=/opt/proof/results; mkdir -p "$OUT"; exec > >(tee -a "$OUT/01b-layout.log") 2>&1
x() { echo "+ $*"; "$@"; echo "[rc=$?]"; }
u=${2:-alice}; H=/home/$u
show() { echo "-- $H:"; ls -la "$H"; stat -c '%U:%G %a %n' "$H" "$H"/*; findmnt -R -o TARGET,SOURCE,OPTIONS "$H"; }

case "$1" in
make)
  echo "== $(date -u +%T) make layout for $u"
  ls -la "$H"
  for d in apps config user; do
    [ -e "$H/$d" ] || x btrfs subvolume create "$H/$d"
    chown "$u:$u" "$H/$d"; chmod 700 "$H/$d"
  done
  # whatever homed's skeleton put in the root (e.g. .bashrc from /etc/skel)
  for f in "$H"/.[!.]* ; do case "$(basename "$f")" in .identity|.identity-blob) ;; *) echo "skeleton entry: $f"; rm -rf "$f";; esac; done
  x chown root:root "$H"; x chmod 0755 "$H"
  mkdir -p "$H/user/documents" "$H/user/downloads"; chown -R "$u:$u" "$H/user"
  show
  echo "-- can $u create in the root?"; x runuser -u "$u" -- touch "$H/.probe"
  ;;
rofs)
  echo "== $(date -u +%T) read-only root mount for $u"
  for d in apps config user; do x mount --bind "$H/$d" "$H/$d"; done
  x mount -o remount,bind,ro "$H"
  show
  echo "-- root writing to the root (should fail with EROFS):"; x touch "$H/.probe"
  echo "-- $u writing in user/:"; x runuser -u "$u" -- touch "$H/user/probe"; rm -f "$H/user/probe"
  echo "-- homectl update while the root is read-only (homed rewrites ~/.identity):"
  x homectl update "$u" --real-name="Proof $u" --location=lab
  ls -la --time-style=full-iso "$H"/.identity
  ;;
cycle)
  pw=$3
  echo "== $(date -u +%T) deactivate $u"
  t0=$(date +%s%N); x homectl deactivate "$u"; echo "deactivate: $(( ($(date +%s%N)-t0)/1000000 )) ms"
  homectl inspect "$u" | grep -E 'State|Mount'
  ls /dev/mapper; findmnt "$H" || echo "$H not mounted"; ls -la "$H" 2>&1
  echo "== activate $u"
  t0=$(date +%s%N); PASSWORD="$pw" homectl activate "$u"; echo "[rc=$?] activate: $(( ($(date +%s%N)-t0)/1000000 )) ms"
  show
  ;;
esac
