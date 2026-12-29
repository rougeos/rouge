# What the base lets the service rouge-leave do (T878): a polkit rule for its
# user, and the one unit of root's that it may start, which signs a person
# out. Apart from the service's own element (services/leave/leave.bst), whose
# files os/tools/service-check holds to units that run as its own user and to
# no polkit rule: so a change to the service cannot widen its rights.
#
# The rule and the unit's file belong together. The rule goes by the unit's
# name, and systemd asks for the same right for a unit made up under that
# name; it refuses such a one because the file is there (LV2 tries it).
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/leave-rights

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{datadir}/polkit-1/rules.d" 60-rouge-leave.rules
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system" rouge-leave-signout@.service
