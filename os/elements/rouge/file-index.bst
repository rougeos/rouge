# The file index (spec 33; D174, D175): the names under each signed-in
# user's ~/user, for the quick launcher, in one Rust binary (os/file-index):
# - the user unit rouge-file-index.service (session.slice), which keeps the
#   index in memory, answers the desktop on a socket in the user's runtime
#   directory, and saves it in ~/config/cache inside the encrypted folder;
# - the system's root helper rouge-file-changes (socket-activated), which
#   answers each user's own index "which folders changed since G";
# - the rules of what is left out, and the list of system apps that may ask.
# Its unit tests run here, in every build; the speed check runs on the built
# image (base.yml, "Lint and measure"). Enabled by files/presets.
kind: manual

(@):
- include/file-index-sources.yml

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  unitdir: '%{indep-libdir}/systemd/system'
  userunitdir: '%{indep-libdir}/systemd/user'

config:
  build-commands:
  - cargo build --release --frozen --jobs "${MAXJOBS}"
  - mkdir -p test-tmp && TMPDIR="$PWD/test-tmp" cargo test --release --frozen --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 target/release/rouge-file-index "%{install-root}%{bindir}/rouge-file-index"
  - install -Dm644 -t "%{install-root}%{userunitdir}" units/rouge-file-index.service
  - install -Dm644 -t "%{install-root}%{unitdir}" units/rouge-file-changes.socket units/rouge-file-changes.service
  - install -Dm644 rules "%{install-root}%{datadir}/rouge/file-index/rules"
  - install -Dm644 clients "%{install-root}%{datadir}/rouge/file-index/clients"
