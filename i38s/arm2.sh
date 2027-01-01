# The rest of the arm64 half on the disk that is there (no new disk):  bash i38s/arm2.sh
set -u
tree=$(cd "$(dirname "$0")/.." && pwd)
main=$(cd "$tree/../../.." && pwd)
export MAC_VM_DIR="$main/build/mac-vm-i38-settings" MAC_VM_SSH_PORT=2309
trap '"$tree/os/tools/mac-vm" stop; echo "room let go $(date -u +%H:%M:%SZ)"' EXIT
"$tree/os/tools/mac-vm" start --memory 4096 || exit 1
I38_PARTS="${I38_PARTS:-r1 b3 b4 b5 b8 b7}" python3 -Bu "$tree/i38s/arm.py" editors.py
