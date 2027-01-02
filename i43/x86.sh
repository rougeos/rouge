# Started by `sh i43/start SCENARIO.py TASK`; the image is named in i43/image.
set -euo pipefail
. "$(dirname "$0")/image"
echo "TEST image of kit ${I43_PIN:-$PIN} x86_64, $(cat "$OS_JOB_IMAGE"/*.digest 2>/dev/null || true)"
w=$(mktemp -d /var/tmp/i43.XXXXXX)
trap 'sudo rm -rf "$w"' EXIT
mkdir -p "$OS_JOB_FILES" "$w/tools" "$w/guest"
RUNNER_TEMP="$w" GITHUB_ENV="$w/env" GITHUB_PATH="$w/path" os/tools/ci-prepare-vm 45 fsverity e2fsprogs >"$w/prepare.log" 2>&1
export PATH="$w/venv/bin:$PATH"
os/tools/test-keys "$w/keys" >"$w/keys.log" 2>&1
zstd -dc "$OS_JOB_IMAGE/seal-tools-x86_64.tar.zst" | sudo tar -C "$w/tools" -xf -
sudo os/tools/load-image "$OS_JOB_IMAGE/rouge-test-x86_64.oci.tar.zst" localhost/rouge-test:unsigned >"$w/load.log" 2>&1
sudo SEAL_OUT="$w/sealed" os/tools/seal-image "$w/tools" localhost/rouge-test:unsigned localhost/rouge-test:sealed "$w/keys" >"$w/seal.log" 2>&1
sudo env PATH="$PATH" os/tools/make-disk-subvol localhost/rouge-test:sealed "$w/test.raw" 48G 1G >"$w/install.log" 2>&1
sudo podman rmi -af >/dev/null 2>&1 || true
rm -f "$OS_JOB_IMAGE"/rouge-test-x86_64.oci.tar.zst 2>/dev/null || true
df -h /var/tmp | tail -1
st=0
sudo env PATH="$PATH" I43_H="${I43_H:-800}" I43_W="${I43_W:-1280}" I43_PIN="${I43_PIN:-$PIN}" I43_HOST="${I43_HOST:-x86.py}" timeout -k 30 "33m" python3 -Bu "i43/${I43_HOST:-x86.py}" "$w" "$OS_JOB_FILES" "${1:-}" || st=$?
sudo chown -R "$(id -u)" "$OS_JOB_FILES"
rm -f "$OS_JOB_FILES"/*.ppm
exit $st
