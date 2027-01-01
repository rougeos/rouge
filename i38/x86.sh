# A hosted job of os/tools/hosted with --setup vm --image 53094795839:  bash i38/x86.sh SCENARIO...
set -euo pipefail
echo "TEST image 38 x86_64, $(cat "$OS_JOB_IMAGE"/*.digest 2>/dev/null || true)"
w=$(mktemp -d /var/tmp/i38.XXXXXX)
trap 'sudo rm -rf "$w"' EXIT
RUNNER_TEMP="$w" GITHUB_ENV="$w/env" GITHUB_PATH="$w/path" os/tools/ci-prepare-vm 45 fsverity e2fsprogs >"$w/prepare.log" 2>&1
export PATH="$w/venv/bin:$PATH"
os/tools/test-keys "$w/keys" >"$w/keys.log" 2>&1
mkdir "$w/tools" "$w/guest"
ls -l "$OS_JOB_IMAGE"
sha256sum "$OS_JOB_IMAGE"/rouge-test-x86_64.oci.tar.zst
zstd -dc "$OS_JOB_IMAGE/seal-tools-x86_64.tar.zst" | sudo tar -C "$w/tools" -xf -
sudo os/tools/load-image "$OS_JOB_IMAGE/rouge-test-x86_64.oci.tar.zst" localhost/rouge-test:unsigned >"$w/load.log" 2>&1
sudo SEAL_OUT="$w/sealed" os/tools/seal-image "$w/tools" localhost/rouge-test:unsigned localhost/rouge-test:sealed "$w/keys" >"$w/seal.log" 2>&1
sudo env PATH="$PATH" os/tools/make-disk-subvol localhost/rouge-test:sealed "$w/test.raw" 24G 1G >"$w/install.log" 2>&1
st=0
for s in "$@"; do
  sudo env PATH="$PATH" I38_WHICH="${I38_WHICH:-dock sizes}" I38_VIEWS="${I38_VIEWS:-list icons columns}" I38_COUNTS="${I38_COUNTS:-2 5 50}" I38_CASES="${I38_CASES:-}" timeout 30m python3 -Bu i38/x86.py "$w" "$OS_JOB_FILES" "$s" || st=$?
done
exit $st
