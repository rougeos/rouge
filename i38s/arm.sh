# The arm64 half in this Mac's virtual machine, in one start:  bash i38s/arm.sh  (never a hosted job)
set -u
tree=$(cd "$(dirname "$0")/.." && pwd)
main=$(cd "$tree/../../.." && pwd)
export MAC_VM_DIR="$main/build/mac-vm-i38-settings" MAC_VM_SSH_PORT=2309
mkdir -p "$tree/build"
flag="$tree/build/hold"
rm -f "$flag.got"
touch "$flag"
orb -m rouge-base env HEAVY_LIMIT=7200 HEAVY_NO_CACHE=1 "$main/build/locks/heavy" sh -c "touch '$flag.got'; while [ -e '$flag' ]; do sleep 5; done" &
trap '"$tree/os/tools/mac-vm" stop; rm -f "$flag" "$flag.got"; echo "room let go $(date -u +%H:%M:%SZ)"' EXIT
while [ ! -e "$flag.got" ]; do sleep 10; done
echo "lock held $(date -u +%H:%M:%SZ)"
"$tree/os/tools/mac-vm" make 53109605417 --size 32G || exit 1
"$tree/os/tools/mac-vm" start --memory 4096 || exit 1
I38_PARTS="${I38_PARTS:-b1 b2 b3 b4 b5 b8 b7}" python3 -Bu "$tree/i38s/arm.py" settings.py new39.py editors.py
