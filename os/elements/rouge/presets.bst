# What runs at boot (spec 08 section 2.2, spec 24 section 12).
#
# Our systemd preset files. The image is composed with `systemctl preset-all`
# and `systemctl --global preset-all` (freedesktop-sdk's prepare-image.sh, run
# by include/oci-image.yml). Ours sort first and end with `disable *`, so a
# system or user unit is enabled only if one of our files names it.
#
# And the stamp that keeps the ConditionNeedsUpdate=/var units from running
# at every boot: /var is a new tmpfs at every boot (systemd.volatile=state),
# so without /var/.updated systemd would rebuild the journal catalog and run
# systemd-update-done each time. The image ships /etc/.updated and a journal
# catalog built when the image is composed (include/oci-image.yml).
#
# And a drop-in that keeps systemd-network-generator.service from running:
# systemd-networkd enables it with itself (Also=), which no preset can stop.
kind: manual

sources:
- kind: local
  path: files/presets

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system-preset" 10-rouge.preset
  - install -Dm644 10-rouge-user.preset "%{install-root}%{indep-libdir}/systemd/user-preset/10-rouge.preset"
  - install -Dm644 rouge-boot-once.conf "%{install-root}%{indep-libdir}/tmpfiles.d/rouge-boot-once.conf"
  - install -Dm644 50-rouge-no-network-generator.conf "%{install-root}%{indep-libdir}/systemd/system/systemd-network-generator.service.d/50-rouge-no-network-generator.conf"
