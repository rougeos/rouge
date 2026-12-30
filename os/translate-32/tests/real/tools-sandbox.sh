#!/bin/sh
# tools-sandbox.sh FOLDER [CASE...]: the cases of suite.sh in a Flatpak app's sandbox, on a hosted x86_64 runner
# that has a test image in $OS_JOB_IMAGE: natively on the runner (the app may make 32-bit requests there), then
# on the image, translated. The 32-bit system of rootfs.sh is the app's runtime. Files in FOLDER/res.
set -e
here=$(cd "$(dirname "$0")" && pwd)
folder=$(mkdir -p "$1" && cd "$1" && pwd)
shift
t() { echo "== $1 at $(($(date +%s) - begun)) s"; }
begun=$(date +%s)
t packages
"$here/../../../tools/ci-apt-install" --no-install-recommends python3-virt-firmware flatpak >/dev/null
mkdir -p "$folder/files" "$folder/res"
t rootfs
"$here/rootfs.sh" "$folder" >"$folder/rootfs.log" 2>&1 || { tail -30 "$folder/rootfs.log"; exit 1; }
t runtime
runtime=$folder/runtime app=$folder/app
sudo mkdir -p "$runtime"
sudo cp -a "$folder/rootfs/usr" "$runtime/usr"
sudo cp -a "$folder/rootfs/etc" "$runtime/usr/etc"
sudo rm -rf "$folder/rootfs"
sudo chown -R "$(id -u):$(id -g)" "$runtime"
chmod -R u+rwX "$runtime"
printf '[Runtime]\nname=org.rouge.Test.Real32\nruntime=org.rouge.Test.Real32/x86_64/1\nsdk=org.rouge.Test.Real32/x86_64/1\n' >"$runtime/metadata"
mkdir -p "$app/files/bin" "$app/export"
printf '[Application]\nname=org.rouge.Test.Real\nruntime=org.rouge.Test.Real32/x86_64/1\nsdk=org.rouge.Test.Real32/x86_64/1\ncommand=true\n' >"$app/metadata"
flatpak build-export --runtime --files=usr --arch=x86_64 "$folder/files/repo" "$runtime" 1 >/dev/null
flatpak build-export --arch=x86_64 "$folder/files/repo" "$app" 1 >/dev/null
rm -rf "$runtime"
t native
flatpak --user remote-add --no-gpg-verify real-tools "file://$folder/files/repo"
flatpak --user install -y --noninteractive real-tools org.rouge.Test.Real >/dev/null
dbus-run-session timeout 1500 flatpak run --allow=multiarch --command=bash org.rouge.Test.Real /usr/share/real/suite.sh /var/data/out "$@" \
    2>"$folder/res/native.err" | tee "$folder/files/native.lines"
cp -r "$HOME/.var/app/org.rouge.Test.Real/data/out" "$folder/files/native-out"
rm -rf "$folder/files/native-out"/work-* "$folder/files/native-out/home"
tail -30 "$folder/files/native-out/pytests.log" || true
cp -r "$folder/files/native-out" "$folder/files/native.lines" "$folder/res/"
rm -rf "$HOME/.local/share/flatpak" "$HOME/.var/app"
t translator
(cd "$here/../.." && CARGO_TARGET_DIR="$folder/target" cargo build -q --release --locked)
cp "$folder/target/release/rouge-translate-32" "$folder/files/translator"
rm -rf "$folder/target"
tar -C "$folder/files" -cf "$folder/files.raw" .
truncate -s $(( ($(stat -c %s "$folder/files.raw") + 1048575) / 1048576 * 1048576 )) "$folder/files.raw"
rm -rf "$folder/files"
keys=$(mktemp -d /var/tmp/keys.XXXXXX)
sudo mkdir -p /var/tmp/seal-tools
t tools; zstd -d -c "$OS_JOB_IMAGE/seal-tools-x86_64.tar.zst" | sudo tar -C /var/tmp/seal-tools -xf -
t load; sudo "$here/../../../tools/load-image" "$OS_JOB_IMAGE/rouge-test-x86_64.oci.tar.zst" localhost/rouge-test:unsigned
t keys; "$here/../../../tools/test-keys" "$keys" >/dev/null
t seal; sudo "$here/../../../tools/seal-image" /var/tmp/seal-tools localhost/rouge-test:unsigned localhost/rouge-test:sealed "$keys" >/var/tmp/seal.log 2>&1 || { tail -30 /var/tmp/seal.log; exit 1; }
t disk; sudo "$here/../../../tools/make-disk-subvol" localhost/rouge-test:sealed /var/tmp/test.raw 26G 1G >/var/tmp/disk.log 2>&1 || { tail -30 /var/tmp/disk.log; exit 1; }
sudo podman rmi -af >/dev/null 2>&1 || true
t test
timeout 2400 sudo env PATH="$PATH" python3 -B "$here/drive.py" tools "$folder/files.raw" "$folder/res" \
    --disk /var/tmp/test.raw --keys "$keys" --out "$folder/res" --work /var/tmp/work --memory 8192 --size 6G || echo "drive.py: exit $?"
t end
sudo chmod -R a+rX "$folder/res"
