# rouge-who (spec 32 section 1, D88, D173): who a process is, and who holds
# a file, a mount, a port, a lock or a device, for the system's own
# messages. A socket-activated system service, its client library's command
# who-holds, and the table of plain names for the units we ship. One Rust
# crate (os/who). Its unit tests run here, in every build (test-count:
# what the sandbox cannot run is reported as skipped, and the build fails
# if fewer than the floor ran).
kind: manual

(@):
- include/who-sources.yml

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

# busctl and systemctl (logind's inhibitors, a unit's description) come
# with systemd in rouge/system.bst, which lists this element.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  unitdir: '%{indep-libdir}/systemd/system'

config:
  build-commands:
  - cargo build --release --frozen --jobs "${MAXJOBS}"
  - ./test-count 30 --release --frozen --lib --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 target/release/rouge-who "%{install-root}%{libexecdir}/rouge/rouge-who"
  - install -Dm755 target/release/who-holds "%{install-root}%{bindir}/who-holds"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-who.service rouge-who.socket
  # Enabled by rouge/presets.bst's preset file; the static link keeps it on
  # as the account service's does.
  - install -d "%{install-root}%{unitdir}/sockets.target.wants"
  - ln -s ../rouge-who.socket "%{install-root}%{unitdir}/sockets.target.wants/rouge-who.socket"
  - install -Dm644 names "%{install-root}%{datadir}/rouge/who/names"
  - install -Dm644 system-apps "%{install-root}%{indep-libdir}/rouge/system-apps"
  # The service's own user. zz-: sysusers gives out IDs in the order of its
  # files, so a new user last leaves every other user's ID as it was.
  - install -Dm644 sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/zz-rouge-who.conf"
