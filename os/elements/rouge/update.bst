# rouge-update, the system's one update command (tasks T262 and T265, D185):
# what the update needs free, that room asked of the account service, then
# bootc. People, Settings and the timer use it; see files/update/rouge-update.
# In the product image and so in the TEST image; listed by rouge/system.bst.
kind: manual

sources:
- kind: local
  path: files/update

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# skopeo comes with rouge/bootc.bst; the account service with
# rouge/accounts.bst (rouge-update goes on without it).
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/python3.bst
- rouge/bootc.bst

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'

config:
  install-commands:
  - install -Dm755 rouge-update "%{install-root}%{bindir}/rouge-update"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-update.service rouge-update.timer
