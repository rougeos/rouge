#!/bin/sh
# wine.sh FOLDER: the Wine trial, on a hosted x86_64 runner that has a test image in $OS_JOB_IMAGE: the
# console cases natively on the runner first, then all of it in the sandbox on the image. Files in FOLDER/res.
set -e
here=$(cd "$(dirname "$0")" && pwd)
folder=$(mkdir -p "$1" && cd "$1" && pwd)
. "$here/wine-pins.sh"
t() { echo "== $1 at $(($(date +%s) - begun)) s"; }
begun=$(date +%s)
t packages
"$here/../../../tools/ci-apt-install" --no-install-recommends python3-virt-firmware flatpak bc unzip >/dev/null
mkdir -p "$folder/files/win" "$folder/res" "$folder/get"
t programs
fetch() { curl -sSfL --max-time 300 --retry 3 -o "$folder/get/$1" "$2"; echo "$3  $folder/get/$1" | sha256sum -c --quiet; }
fetch npp.zip "$NPP_URL" "$NPP_SHA256"
fetch 7z-setup.exe "$ZIP7_URL" "$ZIP7_SHA256"
fetch 7zr.exe "$ZIP7R_URL" "$ZIP7R_SHA256"
win=$folder/files/win
unzip -q "$folder/get/npp.zip" -d "$win/npp"
cp "$folder/get/7z-setup.exe" "$folder/get/7zr.exe" "$win/"
python3 -I -c 'import random,sys; r=random.Random(7); w=["".join(r.choices("abcdefghij",k=r.randint(2,8))) for _ in range(2000)]
with open(sys.argv[1],"w") as f:
    for _ in range(100000): f.write(" ".join(r.choices(w,k=10))+"\n")' "$win/input"
printf 'A text shown by a 32-bit Windows program on the test image.\r\nSecond line.\r\n' >"$win/input.txt"
t translator
(cd "$here/../.." && CARGO_TARGET_DIR="$folder/target" cargo build -q --release --locked)
cp "$folder/target/release/rouge-translate-32" "$folder/files/translator"
cp "$here/wine-pins.sh" "$here/wine-console.sh" "$folder/files/"
tar -C "$folder/files" -cf "$folder/files.raw" .
truncate -s $(( ($(stat -c %s "$folder/files.raw") + 1048575) / 1048576 * 1048576 )) "$folder/files.raw"
t native
[ "${TRIAL:-wine}" = default ] || (
    set +e
    flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
    echo "$REFS" | while read -r ref commit; do
        [ -n "$ref" ] || continue
        timeout 900 flatpak --user install -y --noninteractive --no-related --no-deps flathub "$ref" </dev/null >/dev/null 2>&1
        timeout 900 flatpak --user update -y --noninteractive --no-related --no-deps --commit="$commit" "$ref" </dev/null >/dev/null 2>&1
        echo "$ref $(flatpak --user info --show-commit "$ref")"
    done
    native=$HOME/.var/app/org.winehq.Wine/data/real
    mkdir -p "$native"; cp -r "$win/." "$native/"
    dbus-run-session sh "$here/wine-console.sh" "$native" /var/data/real --allow=multiarch
    head -5 "$native"/*.err
) 2>&1 | tee "$folder/res/native.txt"
# Room for the disk.
rm -rf "$HOME/.local/share/flatpak" "$HOME/.var/app" "$folder/target"
keys=$(mktemp -d /var/tmp/keys.XXXXXX)
sudo mkdir -p /var/tmp/seal-tools
t tools; zstd -d -c "$OS_JOB_IMAGE/seal-tools-x86_64.tar.zst" | sudo tar -C /var/tmp/seal-tools -xf -
t load; sudo "$here/../../../tools/load-image" "$OS_JOB_IMAGE/rouge-test-x86_64.oci.tar.zst" localhost/rouge-test:unsigned
t keys; "$here/../../../tools/test-keys" "$keys" >/dev/null
t seal; sudo "$here/../../../tools/seal-image" /var/tmp/seal-tools localhost/rouge-test:unsigned localhost/rouge-test:sealed "$keys" >/var/tmp/seal.log 2>&1 || { tail -30 /var/tmp/seal.log; exit 1; }
t disk; sudo "$here/../../../tools/make-disk-subvol" localhost/rouge-test:sealed /var/tmp/test.raw 26G 1G >/var/tmp/disk.log 2>&1 || { tail -30 /var/tmp/disk.log; exit 1; }
sudo podman rmi -af >/dev/null 2>&1 || true
t test
timeout 2400 sudo env PATH="$PATH" ${WINDOWS:+WINDOWS="$WINDOWS"} TRIAL="${TRIAL:-wine}" python3 -B "$here/drive.py" "${TRIAL:-wine}" "$folder/files.raw" "$folder/res" \
    --disk /var/tmp/test.raw --keys "$keys" --out "$folder/res" --work /var/tmp/work --memory 8192 --size 6G || echo "drive.py: exit $?"
t end
sudo chmod -R a+rX "$folder/res"
