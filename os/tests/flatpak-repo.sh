#!/bin/bash
# A small signed Flatpak repository, made inside the test machine with no
# network (spec 03; os/tests/flatpak-guest.py): a runtime made of the
# machine's own bash and the libraries it loads, and an app on it that asks
# for the whole home folder (which the system's global override must take
# away). Signed with a throwaway key made here.
#
#   flatpak-repo.sh DIR
#
# Leaves DIR/repo (the repository, world-readable), DIR/key.gpg (the public
# key) and DIR/gnupg (the throwaway key's home, root's only). Prints the
# key's fingerprint.
set -euo pipefail
dir=$1
arch=$(flatpak --default-arch)
rm -rf "$dir"
mkdir -p "$dir"
chmod 755 "$dir"
export GNUPGHOME="$dir/gnupg"
mkdir -m 700 "$GNUPGHOME"

gpg --batch --quiet --passphrase '' --quick-gen-key 'Rouge test repository <test@invalid>' ed25519 sign never 2>/dev/null
fpr=$(gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ { print $10; exit }')
gpg --batch --export "$fpr" > "$dir/key.gpg"

# The runtime: bash, the libraries it loads and the loader, at their own
# paths below /usr (a path outside /usr, such as /lib64/ld-linux-x86-64.so.2,
# goes to the same path below /usr: Flatpak links /lib64 to /usr/lib64).
rt="$dir/runtime"
mkdir -p "$rt/usr/bin"
cp -L /usr/bin/bash "$rt/usr/bin/bash"
ln -s bash "$rt/usr/bin/sh"
for loader in /lib64/ld-linux-x86-64.so.2 /lib/ld-linux-aarch64.so.1; do
  [ -e "$loader" ] && break
done
for p in $("$loader" --list /usr/bin/bash | grep -o '/[^ ]*') "$loader"; do
  for q in "$p" "$(readlink -f "$p")"; do
    rel=${q#/usr}
    mkdir -p "$rt/usr$(dirname "$rel")"
    cp -L "$q" "$rt/usr$rel"
  done
done
cat > "$rt/metadata" <<EOF
[Runtime]
name=org.rouge.Test.Platform
runtime=org.rouge.Test.Platform/$arch/1
sdk=org.rouge.Test.Platform/$arch/1
EOF
flatpak build-export --runtime --files=usr --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" \
  "$dir/repo" "$rt" 1 >/dev/null

# The app: one script, which runs what it is given in the sandbox.
app="$dir/app"
mkdir -p "$app/files/bin" "$app/export"
printf '#!/bin/sh\necho hello from org.rouge.Test\n' > "$app/files/bin/hello"
chmod 755 "$app/files/bin/hello"
cat > "$app/metadata" <<EOF
[Application]
name=org.rouge.Test
runtime=org.rouge.Test.Platform/$arch/1
sdk=org.rouge.Test.Platform/$arch/1
command=hello

[Context]
filesystems=home;
EOF
flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$app" stable >/dev/null
flatpak build-update-repo --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" >/dev/null

gpgconf --kill all 2>/dev/null || true
rm -rf "$rt" "$app"
chmod -R a+rX "$dir/repo" "$dir/key.gpg"
echo "$fpr"
