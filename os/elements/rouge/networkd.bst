# systemd-networkd's settings: it gets addresses and sets routes for cables in
# the place of NetworkManager (D461, T2345; specs/42-networks.md), where root
# has set the word `cable` (rouge-network-word, installed here). Nothing enables
# networkd itself, and every computer has the word `present`.
#
# Every wired card has 60-rouge-cable.network. The eight files before it name
# no card. rouge-network gives a card one of them, by a small addition in
# /run/systemd/network that names the card and holds what is that card's alone:
# its place in the order, and a route table of its own. So the program writes
# no whole file of networkd's.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/networkd

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:components/systemd.bst
# Who writes a card's place; its right and its folders are this element's.
- services/cable-write/cable-write.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  # The word that says who holds the cables, and the way back (T2345). Every
  # computer starts with `present`: nothing in the image sets another.
  - install -Dm755 -t "%{install-root}%{bindir}" rouge-network-word
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system" rouge-network-word.service rouge-network-word-back.service rouge-network-word-back.timer rouge-network-word-check.service
  # Nothing starts networkd or its sockets while the word is not `cable`.
  - |
    set -eu
    for unit in systemd-networkd.service systemd-networkd.socket systemd-networkd-varlink.socket systemd-networkd-varlink-metrics.socket systemd-networkd-resolve-hook.socket; do
      install -Dm644 50-rouge-cable-word.conf "%{install-root}%{indep-libdir}/systemd/system/$unit.d/50-rouge-cable-word.conf"
    done
  - install -d "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants"
  - ln -s ../rouge-network-word.service "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants/rouge-network-word.service"
  - |
    set -eu
    d="%{install-root}%{indep-libdir}/systemd/network"
    install -d "$d"
    for n in 1 2 3 4 5 6 7 8; do
      { printf '[Match]\nName=rouge-none\nType=ether\nKind=!*\n\n'; cat cable.network; } > "$d/50-rouge-cable-$n.network"
    done
    # Cards alone: no bridge, no end of a container's cable, no Wi-Fi.
    { printf '[Match]\nType=ether\nKind=!*\n\n'; cat cable.network; } > "$d/60-rouge-cable.network"
    chmod 644 "$d"/*
  # The folders that rouge-cable-write alone writes in.
  - install -Dm644 rouge-cable-write.tmpfiles "%{install-root}%{indep-libdir}/tmpfiles.d/rouge-cable-write.conf"
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/networkd.conf.d" 50-rouge.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system/systemd-networkd-persistent-storage.service.d" 50-rouge-no-stop.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system/systemd-networkd-varlink.socket.d" 50-rouge-varlink.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system/systemd-networkd-varlink-metrics.socket.d" 50-rouge-varlink.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system/systemd-networkd-resolve-hook.socket.d" 50-rouge-resolve-hook.conf
  - install -Dm644 -t "%{install-root}%{datadir}/dbus-1/system.d" rouge-networkd.conf
  - install -Dm644 -t "%{install-root}%{datadir}/polkit-1/rules.d" 60-rouge-networkd.rules

# systemd's own bus file, which opens networkd to everybody. Done when the
# image is composed, as it is another element's file. os/tools/image-absent
# checks it.
public:
  bst:
    integration-commands:
    - |
      cd "%{datadir}/dbus-1/system.d"
      rm org.freedesktop.network1.conf
      others="$(grep -rlF '"org.freedesktop.network1"' . %{sysconfdir}/dbus-1 | grep -vx './rouge-networkd.conf' || true)"
      if [ -n "${others}" ]; then echo "another bus file for networkd: ${others}" >&2; exit 1; fi
