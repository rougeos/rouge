#!/bin/sh
# A trial of T3000, not to land: on a hosted x86_64 runner with the image of a
# base run (os/tools/hosted --setup vm --image RUN), install and start it again
# and again (os/tests/t3000-repeat.py). $1: minutes of starting; $2: seed.
set -eu
minutes=$1 seed=$2
start=$(date +%s)
os/tools/ci-apt-install efitools sbsigntool fsverity e2fsprogs python3-venv python3-cryptography python3-pefile >/dev/null
work=$(mktemp -d /var/tmp/t3000.XXXXXX); keys=$work/keys
python3 -m venv --system-site-packages "$work/venv"
"$work/venv/bin/pip" install -q --no-deps virt-firmware==26.12
PATH=$work/venv/bin:$PATH
os/tools/test-keys "$keys" >/dev/null
sudo mkdir -p /var/tmp/seal-tools /var/tmp/oci/a
zstd -d -c "$OS_JOB_IMAGE"/seal-tools-x86_64.tar.zst | sudo tar -C /var/tmp/seal-tools -xf -
zstd -d -c "$OS_JOB_IMAGE"/rouge-test-x86_64.oci.tar.zst | sudo tar -C /var/tmp/oci/a -xf -
rm -rf "$OS_JOB_IMAGE"
sudo skopeo copy -q oci:/var/tmp/oci/a containers-storage:localhost/rouge-test:unsigned-a
sudo rm -rf /var/tmp/oci/a
sudo SEAL_STEPS=/dev/null os/tools/seal-image /var/tmp/seal-tools localhost/rouge-test:unsigned-a localhost/rouge-test:a "$keys" > "$work/seal.log" 2>&1 || { tail -40 "$work/seal.log"; exit 1; }
sudo env PATH="$PATH" os/tools/make-disk-subvol localhost/rouge-test:a "$work/a.raw" 16G 1G > "$work/install.log" 2>&1 || { tail -40 "$work/install.log"; exit 1; }
sudo chown -R "$(id -u)" "$work"
sudo podman rmi -a -f >/dev/null 2>&1 || true
echo "prepared in $(( $(date +%s) - start )) s"
out=$work/out
rc=0
if [ "$minutes" = fm1 ]; then
  sudo env PATH="$PATH" python3 os/tests/integrity.py --disk "$work/a.raw" --keys "$keys" --tools /var/tmp/seal-tools \
    --kernel rouge --out "$out" --only FM1 --dump /dev/null --uki-cmdline /dev/null || rc=$?
  cat "$out/results.md"; mkdir -p "$OS_JOB_FILES"; cp "$out"/serial-FM1.log "$out"/results.md "$OS_JOB_FILES"/; exit "$rc"
fi
python3 -u -I os/tests/t3000-repeat.py "$work/a.raw" "$keys" "$out" --minutes "$minutes" --seed "$seed" || rc=$?
mkdir -p "$OS_JOB_FILES"
cp "$out"/fail-* "$out"/serial-*fail* "$out"/serial-*noanswer* "$OS_JOB_FILES"/ 2>/dev/null || true
exit "$rc"
