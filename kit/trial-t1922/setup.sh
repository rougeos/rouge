#!/usr/bin/env bash
# A trial, never lands (T1922). A distribution's packages of the typing program, unpacked into the
# job's own folder: no root here, so nothing is installed. Says each package's version, size, license.
set -euo pipefail
T=$(git rev-parse --show-toplevel); D=$T/build/t1922
mkdir -p "$D/rpms" "$D/root"
dnf download -q --resolve --setopt=cachedir="$D/cache" --setopt=install_weak_deps=False --destdir "$D/rpms" \
  fcitx5 fcitx5-hangul fcitx5-chinese-addons fcitx5-chewing dbus-tools foot bubblewrap "$@" >"$D/dnf.log" 2>&1 || { tail -20 "$D/dnf.log"; exit 9; }
cd "$D/root"
for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
echo "== packages fetched: name | version | installed bytes | license"
for r in "$D"/rpms/*.rpm; do rpm -qp --qf '%{NAME} | %{VERSION}-%{RELEASE} | %{SIZE} | %{LICENSE}\n' "$r" 2>/dev/null; done | sort -u
echo "== setuid or setgid files, units, and places on the system bus"
echo "setuid: $(find . -perm /6000 -type f | wc -l)"
find . \( -path '*dbus-1/system*' -o -path '*systemd/system/*' -o -path '*polkit-1*' -o -path '*udev/rules.d*' \) -type f | sort
echo "== what a desktop would show or start by itself"
find . \( -name '*.desktop' -o -path '*autostart*' -o -path '*dbus-1/services*' -o -path '*systemd/user/*' -o -path '*profile.d*' -o -path '*xinput.d*' \) -type f | sort
echo "== the add-ons there are"
ls usr/share/fcitx5/addon usr/share/fcitx5/inputmethod
