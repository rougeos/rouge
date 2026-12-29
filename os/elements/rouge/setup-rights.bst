# What the base lets the setup screens do, and does around them (task T1757):
# a polkit rule for the user rouge-setup, its login session's PAM file, and the
# root's part of the first start's setup (the stick's suggestions, and nothing
# left of the setup once there is an account). Apart from the service's own
# element (services/setup/setup.bst), whose files os/tools/service-check holds
# to units that run as its own user and to no polkit rule: so a change to the
# service cannot widen its rights.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/setup-rights

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# systemd and python3 come with rouge/system.bst, as do rouge/computer.bst,
# whose checks the suggestions use, and the account service.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/polkit.bst
- freedesktop-sdk.bst:components/python3.bst
- rouge/computer.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{datadir}/polkit-1/rules.d" 60-rouge-setup.rules
  - install -Dm644 rouge-setup.pam "%{install-root}%{sysconfdir}/pam.d/rouge-setup"
  - install -Dm755 rouge-setup-state "%{install-root}%{libexecdir}/rouge/setup-state"
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system" rouge-setup-suggestions.service rouge-setup-over.service
