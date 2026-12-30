#!/bin/sh
# tools.sh FOLDER [CASE...]: on a Linux computer that can run 32-bit programs (a hosted x86_64 runner):
# the cases of suite.sh as the kernel runs them, then through the translator under a filter that ends
# whoever makes a 32-bit request, in the same 32-bit system (chroot). Needs sudo, docker, cargo, gcc.
set -e
here=$(cd "$(dirname "$0")" && pwd)
folder=$(mkdir -p "$1" && cd "$1" && pwd)
shift
(cd "$here/../.." && CARGO_TARGET_DIR="$folder/target" cargo build -q --release --locked)
"$here/rootfs.sh" "$folder"
root=$folder/rootfs
sudo cp "$folder/target/release/rouge-translate-32" "$root/usr/libexec/translator"
sudo gcc -O1 -Wall -static -o "$root/usr/libexec/refuse32" "$here/../refuse32.c"
sudo mount -t proc proc "$root/proc"
sudo mount --rbind /dev "$root/dev"
sudo mount -t tmpfs -o mode=1777 tmpfs "$root/tmp"
# As an ordinary user: the tests of files mean nothing for root.
as() { sudo chroot --userspec=1000:1000 "$root" "$@"; }
binfmt=/proc/sys/fs/binfmt_misc
as /usr/share/real/suite.sh /tmp/native "$@" | tee "$folder/native.lines"
printf %s "$(sed "s|@TRANSLATOR@|$root/usr/libexec/translator|" "$here/../../registration")" | sudo tee $binfmt/register >/dev/null
as /usr/libexec/refuse32 /usr/libexec/translator /usr/bin/bash /usr/share/real/suite.sh /tmp/translated "$@" | tee "$folder/translated.lines"
echo -1 | sudo tee $binfmt/rouge-translate-32 >/dev/null
sudo mkdir -p "$folder/out"
sudo cp -r "$root/tmp/native" "$root/tmp/translated" "$folder/out/"
sudo chmod -R a+rX "$folder/out"
while read -r name rest; do
    if cmp -s "$folder/out/native/$name" "$folder/out/translated/$name"; then
        echo "the same: $name"
    else
        echo "NOT THE SAME: $name"
        diff "$folder/out/native/$name" "$folder/out/translated/$name" | head -${LINES_SHOWN:-40}
        head -c 3000 "$folder/out/translated/$name.err"
    fi
done <"$folder/native.lines"
# What the interpreter's tests said of those that differ.
for way in native translated; do
    echo "== $way: the end of the tests' own words"
    tail -25 "$folder/out/$way/pytests.log" 2>/dev/null || true
done
sudo journalctl -t rouge-translate-32 --no-pager -o cat 2>/dev/null | sort | uniq -c | sort -rn | head -30
