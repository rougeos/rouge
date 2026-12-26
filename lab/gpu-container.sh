#!/bin/bash
# Lab helper: the graphics card in a person's own container (spec 37, task
# T1562), on a machine that runs our TEST or dev image with Nvidia's driver,
# over SSH. Run from the Mac:
#
#   lab/gpu-container.sh [--rehearse | --without-modeset]
#
# The image must be one with rouge-gpu-cdi and, for Nvidia, with the list of
# the driver's files: both come with the image, not with this script. It
# makes a throwaway account that pulls Debian, Fedora and Python images from
# Docker Hub into its own folder (Debian's EGL, Vulkan and ffmpeg packages
# too), and checks: nothing of the card without asking; nvidia-smi; a CUDA
# kernel's result; a triangle drawn with EGL and read back; Vulkan; video
# encoded and decoded. A few minutes, most of them downloads.
#
# --rehearse: on a machine with no Nvidia card (our VM), the checks that run
# on any card, with Mesa in the container.
#
# --without-modeset: the card's checks with /dev/nvidia-modeset taken out of
# the description for the run, to learn whether they need it. The description
# is written afresh at the end.
#
# It leaves on the machine: nothing. At the end, also after a failure, the
# account is wiped and /run/gpu-container (in memory) is removed; if this is
# cut off, `rouge-accounts wipe gc...` and a restart do the same.
# Here: build/lab/results/gpu-container-MODE/evidence.txt (and
# gpu-container-card-without-modeset).
#
# LAB_HOST, LAB_SSH_PORT, LAB_SSH_KEY and LAB_KNOWN_HOSTS as for lab/ssh.sh.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
ssh() { "$root/lab/ssh.sh" "$@"; }
die() { echo "lab/gpu-container.sh: $*" >&2; exit 1; }
without=
case "${1:-}" in
  '') mode=card ;;
  --without-modeset) mode=card without=-without-modeset ;;
  --rehearse) mode=rehearse ;;
  *) die "usage: lab/gpu-container.sh [--rehearse | --without-modeset]" ;;
esac

ssh 'command -v rouge-accounts podman >/dev/null' || die "no SSH, or not an image this can run on"
ssh 'test -x /usr/libexec/rouge/gpu-cdi' || die "the image has no rouge-gpu-cdi: it is from before T1562"
if [ "$mode" = card ]; then
  ssh 'test -c /dev/nvidia0 && test -s /usr/share/rouge/gpu/nvidia.mounts' || die "no Nvidia card with its files here"
fi
ssh '! test -e /run/gpu-container' || die "/run/gpu-container is there: an earlier run was cut off (remove it by hand)"

out="$root/build/lab/results/gpu-container-$mode$without"
mkdir -p "$out"
user=gc$((RANDOM % 9000 + 1000))
password=gc-$RANDOM$RANDOM$RANDOM
clean() {
  ssh "rouge-accounts signout $user >/dev/null 2>&1; rouge-accounts wipe $user >/dev/null 2>&1; rm -rf /run/gpu-container${without:+; systemctl restart rouge-gpu-cdi.service}" ||
    echo "lab/gpu-container.sh: the machine was not cleaned (the header says what to undo)" >&2
}
trap clean EXIT

ssh 'mkdir -m 755 /run/gpu-container'
for f in inside.sh cuda.py egl.py; do
  ssh "cat > /run/gpu-container/$f && chmod 644 /run/gpu-container/$f" < "$root/lab/gpu-container/$f"
done
ssh "NEWPASSWORD=$password rouge-accounts create $user --size 12G >/dev/null && PASSWORD=$password rouge-accounts signin $user >/dev/null" ||
  die "the account could not be made"

if [ -n "$without" ]; then
  ssh 'cd /run/cdi && sed -i -e "s|{\"path\":\"/dev/nvidia-modeset\"},\{0,1\}||g" -e "s|,\]|]|g" rouge-nvidia.json rouge-system.json &&
       ! grep -l nvidia-modeset rouge-nvidia.json rouge-system.json' || die "nvidia-modeset could not be taken out"
fi

{
  ssh 'ls -l /run/cdi/; ls -ln /dev/dri /dev/nvidia* 2>/dev/null; podman --version'
  failed=0
  ssh "u=\$(id -u $user); systemctl start user@\$u.service &&
       setpriv --reuid=\$u --regid=\$(id -g $user) --init-groups env XDG_RUNTIME_DIR=/run/user/\$u \
         DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/\$u/bus \
         systemd-run --user --wait --pipe --quiet --collect -- sh /run/gpu-container/inside.sh $mode $without" || failed=1
  echo "failed=$failed"
} 2>&1 | tee "$out/evidence.txt"
grep -qx 'failed=0' "$out/evidence.txt"
