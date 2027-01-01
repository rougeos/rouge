# A hosted job of os/tools/hosted with --setup vm --image 53157862597:  bash trials/air/rehearse.sh WHAT…
set -euo pipefail
echo "TEST image 42 x86_64, $(cat "$OS_JOB_IMAGE"/*.digest 2>/dev/null || true)"
w=$(mktemp -d /var/tmp/air.XXXXXX)
trap 'sudo rm -rf "$w"' EXIT
mkdir -p "$w/tools" "$w/guest"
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
sudo env PATH="$PATH" timeout -k 30 35m python3 -Bu trials/air/rehearse.py "$w" "$@"
