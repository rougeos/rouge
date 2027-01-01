# A hosted job of os/tools/hosted with --setup vm --image 53138396869:  bash i40s/x86.sh SCENARIO
set -euo pipefail
echo "TEST image 42 x86_64, $(cat "$OS_JOB_IMAGE"/*.digest 2>/dev/null || true)"
w=$(mktemp -d /var/tmp/i40.XXXXXX)
trap 'sudo rm -rf "$w"' EXIT
mkdir -p "$OS_JOB_FILES" "$w/tools" "$w/guest"
RUNNER_TEMP="$w" GITHUB_ENV="$w/env" GITHUB_PATH="$w/path" os/tools/ci-prepare-vm 45 fsverity e2fsprogs >"$w/prepare.log" 2>&1
export PATH="$w/venv/bin:$PATH"
os/tools/test-keys "$w/keys" >"$w/keys.log" 2>&1
zstd -dc "$OS_JOB_IMAGE/seal-tools-x86_64.tar.zst" | sudo tar -C "$w/tools" -xf -
sudo os/tools/load-image "$OS_JOB_IMAGE/rouge-test-x86_64.oci.tar.zst" localhost/rouge-test:unsigned >"$w/load.log" 2>&1
# The repaired bundle goes into the image before it is sealed: the service answers
# Software only when what it runs from is the image's own files, unchanged.
mkdir "$w/over" && tar -xzf i40s/dist2.tgz -C "$w/over" app.mjs
at=$(sudo podman run --rm --entrypoint sh localhost/rouge-test:unsigned -c 'find /usr/share/rouge/flatpak/core/app/com.rougeos.Store -name app.mjs -type f | head -1')
echo "bundle in the image: $at"
printf 'FROM localhost/rouge-test:unsigned\nCOPY app.mjs %s\n' "$at" >"$w/over/Containerfile"
sudo podman build -q -t localhost/rouge-test:unsigned "$w/over" >"$w/over.log" 2>&1
sudo SEAL_OUT="$w/sealed" os/tools/seal-image "$w/tools" localhost/rouge-test:unsigned localhost/rouge-test:sealed "$w/keys" >"$w/seal.log" 2>&1
sudo env PATH="$PATH" os/tools/make-disk-subvol localhost/rouge-test:sealed "$w/test.raw" 48G 1G >"$w/install.log" 2>&1
sudo podman rmi -af >/dev/null 2>&1 || true
rm -f "$OS_JOB_IMAGE"/rouge-test-x86_64.oci.tar.zst 2>/dev/null || true
df -h /var/tmp | tail -1
st=0
sudo env PATH="$PATH" I40_ONLY="${I40_ONLY:-h1 h2 h3 h4 h5 h6}" timeout -k 30 "${I40_LIMIT:-33m}" python3 -Bu "i40s/${I40_HOST:-x86.py}" "$w" "$OS_JOB_FILES" "${1:-}" || st=$?
sudo chown -R "$(id -u)" "$OS_JOB_FILES"
rm -f "$OS_JOB_FILES"/*.ppm
exit $st
