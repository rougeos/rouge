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
# And drop-ins: one keeps systemd-network-generator.service from running
# (systemd-networkd enables it with itself through Also=, which no preset can
# stop); one lets systemd-boot-update.service run only in an image that holds
# a signed loader; one keeps systemd-nsresourced's socket out of the user
# database directory, so user lookups do not start it; one keeps the main
# system's half of systemd's TPM setup from running (T096).
#
# And systemd's SSH generator masked (task T216): with sshd in the image it
# would bind a socket-activated sshd at every boot, on an AF_UNIX socket any
# local process can reach and, in a VM, on AF_VSOCK port 22, and it takes
# more listening addresses (TCP included) and keys for every user from the
# credentials ssh.listen and ssh.ephemeral-authorized_keys-all. No image of
# ours uses it: the TEST/dev image runs sshd.service on its own terms
# (test/dev.bst). Integrity test PD checks that the product takes no SSH.
#
# And a setting of PID 1: a higher limit on how often it reads the mount
# table, which held the ESP's mount back for about a second at every boot
# (T096, spec 24 section 12.11).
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
  - install -Dm644 50-rouge-boot-update-signed-only.conf "%{install-root}%{indep-libdir}/systemd/system/systemd-boot-update.service.d/50-rouge-boot-update-signed-only.conf"
  - install -Dm644 50-rouge-nsresourced-not-in-userdb.conf "%{install-root}%{indep-libdir}/systemd/system/systemd-nsresourced.socket.d/50-rouge-nsresourced-not-in-userdb.conf"
  - install -Dm644 50-rouge-no-tpm2-setup.conf "%{install-root}%{indep-libdir}/systemd/system/systemd-tpm2-setup.service.d/50-rouge-no-tpm2-setup.conf"
  - install -d "%{install-root}%{sysconfdir}/systemd/system-generators"
  - ln -s /dev/null "%{install-root}%{sysconfdir}/systemd/system-generators/systemd-ssh-generator"
  - install -Dm644 50-rouge-mount-rate-limit.conf "%{install-root}%{indep-libdir}/systemd/system.conf.d/50-rouge-mount-rate-limit.conf"
