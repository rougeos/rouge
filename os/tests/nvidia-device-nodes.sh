#!/bin/sh
# The logic of nvidia-device-nodes (os/files/nvidia/; task T234), with no
# Nvidia card: a fake /proc in a scratch folder, nodes made in its dev/.
# Run as root with CAP_MKNOD (podman leaves it out by default), in the
# image itself, by base.yml's lint step:
#
#   podman run --rm --cap-add=MKNOD -v os/tests:/t:ro IMAGE \
#     sh /t/nvidia-device-nodes.sh \
#     /usr/libexec/rouge/nvidia-device-nodes
#
# Prints one line per check and exits non-zero at the first that fails.
set -eu
H=${1:?the program to test}
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
P=$T/proc N=$T/proc/driver/nvidia D=$T/dev
mkdir -p "$D"
ok() { echo "ok: $*"; }
no() { echo "FAIL: $*" >&2; exit 1; }
# is PATH MAJOR:MINOR OWNER:GROUP MODE (numbers; mode in octal)
is() {
  [ -c "$1" ] && [ ! -L "$1" ] || no "$1 is not a character device"
  got=$(stat -c '%t:%T %u:%g %a' "$1")
  want=$(printf '%x:%x %s %s' "${2%:*}" "${2#*:}" "$3" "$4")
  [ "$got" = "$want" ] || no "$1: $got, wanted $want"
}
devices() {
  mkdir -p "$P"
  { echo "Character devices:"; echo "  1 mem"; for l in "$@"; do echo "$l"; done
    echo; echo "Block devices:"; echo "259 blkext"; echo "195 nvidia-not-a-char"; } > "$P/devices"
}
gpu() {
  mkdir -p "$N/gpus/$1"
  printf 'Model: \t\t NVIDIA GeForce RTX 5080\nIRQ:   \t\t 180\nGPU UUID: \t GPU-0\nDevice Minor: \t %s\nBus Location: \t %s\n' "$2" "$1" > "$N/gpus/$1/information"
}
params() {
  mkdir -p "$N"
  { echo "ResmanDebugLevel: 4294967295"; echo "DeviceFileUID: $1"; echo "DeviceFileGID: $2"
    echo "DeviceFileMode: $3"; echo "ModifyDeviceFiles: $4"; echo 'RegistryDwords: ""'; } > "$N/params"
}
run() { "$H" --root "$T" > "$T/out" 2>&1 || { cat "$T/out"; no "the program failed"; }; }
count() { ls "$D" | grep -c '^nvidia' || true; }

# 1. No Nvidia driver (no /proc/driver/nvidia): nothing made, success.
devices "  4 tty"
run
[ "$(count)" = 0 ] || no "nodes made without Nvidia's driver"
ok "without the driver, nothing is made"

# 2. nvidia alone, one card at minor 0, the driver's defaults.
devices "195 nvidia" "195 nvidiactl"
params 0 0 438 1
gpu 0000:01:00.0 0
run
is "$D/nvidiactl" 195:255 0:0 666
is "$D/nvidia0" 195:0 0:0 666
[ ! -e "$D/nvidia-modeset" ] && [ ! -e "$D/nvidia-uvm" ] || no "modeset or uvm nodes without their modules"
ok "nvidia: nvidiactl 195:255 and nvidia0 195:0, root:root 0666, nothing else"

# 3. All modules, a second card at minor 1, uvm at a dynamic major.
devices "195 nvidia" "195 nvidiactl" "195 nvidia-modeset" "508 nvidia-uvm"
gpu 0000:02:00.0 1
run
is "$D/nvidia1" 195:1 0:0 666
is "$D/nvidia-modeset" 195:254 0:0 666
is "$D/nvidia-uvm" 508:0 0:0 666
is "$D/nvidia-uvm-tools" 508:1 0:0 666
[ "$(count)" = 6 ] || no "$(count) nodes, wanted 6: $(ls "$D")"
ok "all modules, two cards: nvidia0, nvidia1, nvidiactl, nvidia-modeset, nvidia-uvm 508:0, nvidia-uvm-tools 508:1"

# 4. Again: nothing changes, the nodes keep their inodes.
i=$(stat -c %i "$D/nvidiactl")
run
[ "$(stat -c %i "$D/nvidiactl")" = "$i" ] || no "a correct node was made again"
[ ! -s "$T/out" ] || { cat "$T/out"; no "a second run reported changes"; }
ok "a second run changes nothing"

# 5. nvidia-uvm loaded again under another major; a wrong file in place of
# nvidia0; a mode changed by hand: each is put right.
devices "195 nvidia" "195 nvidiactl" "195 nvidia-modeset" "509 nvidia-uvm"
rm -f "$D/nvidia0"; echo x > "$D/nvidia0"
chmod 600 "$D/nvidiactl"
run
is "$D/nvidia-uvm" 509:0 0:0 666
is "$D/nvidia-uvm-tools" 509:1 0:0 666
is "$D/nvidia0" 195:0 0:0 666
is "$D/nvidiactl" 195:255 0:0 666
ls "$D" | grep -q 'nvidia-device-nodes' && no "a temporary file was left: $(ls "$D")"
ok "a new uvm major, a wrong file and a changed mode are put right"

# 6. The driver's own settings: a group and mode 0660 (NVreg_DeviceFileGID,
# NVreg_DeviceFileMode) for the nvidia nodes; uvm stays root 0666.
params 0 39 432 1
run
is "$D/nvidiactl" 195:255 0:39 660
is "$D/nvidia0" 195:0 0:39 660
is "$D/nvidia-modeset" 195:254 0:39 660
is "$D/nvidia-uvm" 509:0 0:0 666
ok "NVreg_DeviceFileGID=39 and NVreg_DeviceFileMode=0660 are followed"

# 7. NVreg_ModifyDeviceFiles=0: nothing is touched.
rm -f "$D"/nvidia*
params 0 0 438 0
run
[ "$(count)" = 0 ] || no "nodes made with ModifyDeviceFiles=0"
ok "ModifyDeviceFiles=0: nothing is made"

# 8. Several runs at once leave every node whole.
params 0 0 438 1
for k in 1 2 3 4 5 6 7 8; do "$H" --root "$T" > /dev/null 2>&1 & done
wait
for n in nvidiactl nvidia0 nvidia1 nvidia-modeset nvidia-uvm nvidia-uvm-tools; do [ -c "$D/$n" ] || no "$n missing after runs at once"; done
ls "$D" | grep -q 'nvidia-device-nodes' && no "a temporary file was left: $(ls "$D")"
ok "eight runs at once: every node made, nothing left over"
echo "nvidia-device-nodes: all checks passed"
