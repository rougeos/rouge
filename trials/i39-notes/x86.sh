#!/bin/bash
# Hosted x86_64: the TEST image of $OS_JOB_IMAGE sealed with keys made here, installed, booted with a
# screen, and driven by the script named (notes or software). Nothing reaches the network.
set -euo pipefail
what=$1
here=$PWD/trials/i39-notes
[[ "$CI" = true && -d "$OS_JOB_IMAGE" && -d "$OS_JOB_FILES" && $(uname -m) = x86_64 && -e /dev/kvm ]]
sha256sum "$OS_JOB_IMAGE/rouge-test-x86_64.oci.tar.zst"
w=$(mktemp -d /var/tmp/i39n.XXXXXX)
mkdir "$w/tools" "$w/guest"
RUNNER_TEMP="$w" GITHUB_ENV="$w/env" GITHUB_PATH="$w/path" os/tools/ci-prepare-vm 41 fsverity e2fsprogs >"$w/prepare.log" 2>&1 || { tail -8 "$w/prepare.log"; exit 1; }
export PATH="$w/venv/bin:$PATH"
os/tools/test-keys "$w/keys" >"$w/keys.log" 2>&1
zstd -dc "$OS_JOB_IMAGE/seal-tools-x86_64.tar.zst" | sudo tar -C "$w/tools" -xf -
sudo os/tools/load-image "$OS_JOB_IMAGE/rouge-test-x86_64.oci.tar.zst" localhost/rouge-test:unsigned >"$w/load.log" 2>&1 || { tail -8 "$w/load.log"; exit 1; }
sudo SEAL_OUT="$w/sealed" os/tools/seal-image "$w/tools" localhost/rouge-test:unsigned localhost/rouge-test:sealed "$w/keys" >"$w/seal.log" 2>&1 || { tail -8 "$w/seal.log"; exit 1; }
sudo env PATH="$PATH" os/tools/make-disk-subvol localhost/rouge-test:sealed "$w/test.raw" 24G 1G >"$w/install.log" 2>&1 || { tail -8 "$w/install.log"; exit 1; }
sudo rm -f "$OS_JOB_IMAGE"/*.zst
echo prepared
sudo env PATH="$PATH" timeout -k 20 25m python3 -EBu "$here/x86.py" "$w" "$OS_JOB_FILES" "$what"
