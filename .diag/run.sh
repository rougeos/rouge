# Temporary, never merged: groups of the integrity tests on a hosted runner.
set -e
only=$1
sudo apt-get install -y -q sbsigntool skopeo python3-venv python3-cryptography python3-pefile btrfs-progs dosfstools e2fsprogs fsverity zstd >/dev/null
[ -e /etc/apparmor.d/usr.bin.swtpm ] && sudo apparmor_parser -R /etc/apparmor.d/usr.bin.swtpm || true
python3 -m venv --system-site-packages /var/tmp/venv
/var/tmp/venv/bin/pip install -q --no-deps virt-firmware==26.12
export PATH=/var/tmp/venv/bin:$PATH
keys=$(mktemp -d /var/tmp/keys.XXXXXX)
mkdir -p out
sudo mkdir -p /var/tmp/seal-tools
zstd -d -c "$OS_JOB_IMAGE/seal-tools-x86_64.tar.zst" | sudo tar -C /var/tmp/seal-tools -xf -
sudo os/tools/load-image "$OS_JOB_IMAGE/rouge-test-x86_64.oci.tar.zst" localhost/rouge-test:unsigned >/dev/null
os/tools/test-keys "$keys" >/dev/null
sudo SEAL_OUT=out/seal-test os/tools/seal-image /var/tmp/seal-tools localhost/rouge-test:unsigned localhost/rouge-test:sealed "$keys" >/var/tmp/seal.log 2>&1 || { tail -30 /var/tmp/seal.log; exit 1; }
sudo env PATH="$PATH" os/tools/make-disk-subvol localhost/rouge-test:sealed out/test.raw 12G 1G >/var/tmp/disk.log 2>&1 || { tail -30 /var/tmp/disk.log; exit 1; }
sudo chown "$(id -u)" out/*.raw
code=0
sudo env PATH="$PATH" python3 os/tests/integrity.py --disk out/test.raw --dump out/seal-test/rootfs.dump.zst --uki-cmdline out/seal-test/uki-cmdline.txt \
  --keys "$keys" --tools /var/tmp/seal-tools --kernel rouge --out out/results --only "$only" >out/integrity.log 2>&1 || code=$?
grep -E "DIAG|alone-made|^== |BS12|BS13 carol|not as wanted" out/integrity.log | cut -c1-1500 | head -3000
sudo cp out/integrity.log "$OS_JOB_FILES/" && sudo chown "$(id -u)" "$OS_JOB_FILES/integrity.log"
exit $code
