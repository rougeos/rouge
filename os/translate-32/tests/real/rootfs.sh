#!/bin/sh
# rootfs.sh FOLDER: a 32-bit Debian system as FOLDER/rootfs, for the trials with real programs (suite.sh).
# The base is one image by its digest, the packages those of one moment of snapshot.debian.org, which apt
# checks against the archive's signature. Needs docker and root's chroot (sudo).
set -e
here=$(cd "$(dirname "$0")" && pwd)
folder=$(mkdir -p "$1" && cd "$1" && pwd)
image=i386/debian@sha256:4e7ef04cc1b3a53f7c4ddfb86fdf6dee912d19213d568d45a496a7268be7d9fe
moment=20261220T000000Z
docker rm -f real-rootfs >/dev/null 2>&1 || true
timeout 900 docker run --name real-rootfs "$image" sh -ec "
    rm -f /etc/apt/sources.list.d/*
    echo 'deb http://snapshot.debian.org/archive/debian/$moment trixie main' >/etc/apt/sources.list
    export DEBIAN_FRONTEND=noninteractive
    for n in 1 2 3; do apt-get -o Acquire::Check-Valid-Until=false -o Acquire::Retries=5 update && break; done
    apt-get -o Acquire::Retries=5 install -y --no-install-recommends \
        python3 libpython3.13-testsuite xz-utils zstd pigz lame ffmpeg perl >/dev/null
    apt-get clean
    dpkg-query -W -f '\${Package} \${Version}\n' python3 bash dash coreutils xz-utils zstd pigz lame ffmpeg perl-base libc6
"
sudo rm -rf "$folder/rootfs"
mkdir -p "$folder/rootfs"
docker export real-rootfs | sudo tar -C "$folder/rootfs" -xf -
docker rm real-rootfs >/dev/null
sudo mkdir -p "$folder/rootfs/usr/share/real"
sudo cp "$here/suite.sh" "$here/inputs.py" "$here/scripts.py" "$folder/rootfs/usr/share/real/"
# The inputs, made once, so that every way of running reads the same bytes.
sudo chroot "$folder/rootfs" /usr/bin/python3 -I /usr/share/real/inputs.py /usr/share/real
sudo chmod -R a+rX "$folder/rootfs/usr/share/real"
