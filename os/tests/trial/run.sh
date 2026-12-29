# Trial only (T2657): on a hosted runner, from the repository's root.
set -e
python3 -m venv --system-site-packages /var/tmp/venv && /var/tmp/venv/bin/pip install -q --no-deps virt-firmware==26.12
export PATH="$PATH:/var/tmp/venv/bin"
sudo apt-get install -y -qq python3-pefile python3-cryptography >/dev/null
keys=$(mktemp -d /var/tmp/keys.XXXXXX)
sudo mkdir -p /var/tmp/seal-tools
zstd -d -c "$OS_JOB_IMAGE/seal-tools-x86_64.tar.zst" | sudo tar -C /var/tmp/seal-tools -xf -
sudo os/tools/load-image "$OS_JOB_IMAGE/rouge-test-x86_64.oci.tar.zst" localhost/rouge-test:unsigned >/dev/null
os/tools/test-keys "$keys" >/dev/null
sudo os/tools/seal-image /var/tmp/seal-tools localhost/rouge-test:unsigned localhost/rouge-test:sealed "$keys" >/var/tmp/seal.log 2>&1 || { tail -30 /var/tmp/seal.log; exit 1; }
sudo os/tools/make-disk-subvol localhost/rouge-test:sealed /var/tmp/test.raw 12G 1G >/var/tmp/disk.log 2>&1 || { tail -30 /var/tmp/disk.log; exit 1; }
sudo podman rmi -f localhost/rouge-test:sealed localhost/rouge-test:unsigned >/dev/null
echo "installed at $SECONDS s"
sudo env PATH="$PATH" python3 -B os/tests/trial/host.py /var/tmp/test.raw "$keys" /var/tmp/t2657-out "$@" || rc=$?
sudo cp /var/tmp/t2657-out/journal-CDE.log "$OS_JOB_FILES/" 2>/dev/null && sudo chmod 644 "$OS_JOB_FILES"/*.log || true
exit ${rc:-0}
