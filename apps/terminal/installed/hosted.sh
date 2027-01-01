#!/bin/bash
# The x86_64 half of the installed Terminal trial, on a hosted runner: hosted.sh PART...
set -euo pipefail
w="$(mktemp -d /tmp/i39.XXXXXX)"
chmod 755 "$w"
mkdir -p "$OS_JOB_FILES" "$w/tools"; export TMPDIR="$w"
RUNNER_TEMP="$w" GITHUB_ENV="$w/env" GITHUB_PATH="$w/path" os/tools/ci-prepare-vm 41 fsverity e2fsprogs >"$w/prepare.log" 2>&1 || { tail -8 "$w/prepare.log"; exit 1; }
export PATH="$w/venv/bin:$PATH"
sha256sum "$OS_JOB_IMAGE"/rouge-test-x86_64.oci.tar.zst | cut -c1-16
os/tools/test-keys "$w/keys" >"$w/keys.log" 2>&1
zstd -dc "$OS_JOB_IMAGE/seal-tools-x86_64.tar.zst" | sudo tar -C "$w/tools" -xf -
sudo os/tools/load-image "$OS_JOB_IMAGE/rouge-test-x86_64.oci.tar.zst" localhost/rouge-test:unsigned >"$w/load.log" 2>&1
sudo SEAL_OUT="$w/sealed" os/tools/seal-image "$w/tools" localhost/rouge-test:unsigned localhost/rouge-test:sealed "$w/keys" >"$w/seal.log" 2>&1 || { tail -8 "$w/seal.log"; exit 1; }
sudo env PATH="$PATH" os/tools/make-disk-subvol localhost/rouge-test:sealed "$w/test.raw" 24G 1G >"$w/install.log" 2>&1 || { tail -8 "$w/install.log"; exit 1; }
sudo env PATH="$PATH" timeout -k 20 36m python3 -Bu apps/terminal/installed/drive.py x86 "$w/test.raw" "$w/keys" "$OS_JOB_FILES" "$@"
sudo chown -R "$(id -u)" "$OS_JOB_FILES"
rm -f "$OS_JOB_FILES"/vars-* "$OS_JOB_FILES"/*.ppm "$OS_JOB_FILES"/serial-*
