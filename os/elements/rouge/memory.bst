# Memory (task T085; spec 32 section 2): compressed swap in memory (zram)
# and the layout of a user's session that keeps the desktop ahead of apps
# when memory, processor time or process numbers run short (D86).
#
# - /dev/zram0 as swap, sized from the machine's memory, zswap off while it
#   is in use (files/memory/rouge-zram-setup), and the kernel's swap
#   settings (50-rouge-memory.conf).
# - Swap on the disk, off unless switched on (rouge-disk-swap, task T086), and
#   no swap for what holds passwords (no-swap.conf).
# - A user's session: drop-ins for the user manager's standard slices.
#   session.slice holds the desktop's own services and is never a candidate
#   for systemd-oomd; app.slice holds apps, one scope or service each, and is
#   the only group systemd-oomd ends things in; each has a tasks limit.
#   The desktop installs its compositor and shell as user services in
#   session.slice (spec 32 section 2.1).
# - rougeinstall.slice, where apps are downloaded and installed: between the
#   two, with a limit on memory (T2605).
#
# Every number is a named setting in its file, with where it came from.
# Listed by rouge/system.bst; enabled by files/presets/10-rouge.preset.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/memory

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# cryptsetup and util-linux (rouge-disk-swap) come with rouge/system.bst, which
# lists this element.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'
  userunitdir: '%{indep-libdir}/systemd/user'

config:
  install-commands:
  - install -Dm755 rouge-zram-setup "%{install-root}%{libexecdir}/rouge/zram-setup"
  - install -Dm755 rouge-disk-swap "%{install-root}%{libexecdir}/rouge/disk-swap"
  # What holds passwords and keys never goes to swap (task T086).
  - |
    set -eu
    for u in user-849.slice user-855.slice; do
      install -Dm644 no-swap.conf "%{install-root}%{unitdir}/$u.d/50-rouge-no-swap.conf"
    done
    install -Dm644 no-swap-service.conf "%{install-root}%{unitdir}/polkit-agent-helper@.service.d/50-rouge-no-swap.conf"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-zram-setup.service dev-zram0.swap
  - install -Dm644 50-rouge-memory.conf "%{install-root}%{indep-libdir}/sysctl.d/50-rouge-memory.conf"
  - install -Dm644 session.slice.conf "%{install-root}%{userunitdir}/session.slice.d/50-rouge.conf"
  - install -Dm644 app.slice.conf "%{install-root}%{userunitdir}/app.slice.d/50-rouge.conf"
  - install -Dm644 rougeinstall.slice "%{install-root}%{userunitdir}/rougeinstall.slice"
  - install -Dm644 app-scope.conf "%{install-root}%{userunitdir}/app-.scope.d/50-rouge.conf"
  - install -Dm644 app-service.conf "%{install-root}%{userunitdir}/app-.service.d/50-rouge.conf"
