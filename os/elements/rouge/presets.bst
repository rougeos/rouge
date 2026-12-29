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
# And drop-ins: one lets systemd-boot-update.service run only in an image that
# holds a signed loader; one keeps the main
# system's half of systemd's TPM setup from running (T096).
#
# And the folders that services watch and no package brings, so that none of
# them looks for one every 4 s (T2279).
#
# And systemd's SSH generator masked (task T216): with sshd in the image it
# would bind a socket-activated sshd at every boot, on an AF_UNIX socket any
# local process can reach and, in a VM, on AF_VSOCK port 22, and it takes
# more listening addresses (TCP included) and keys for every user from the
# credentials ssh.listen and ssh.ephemeral-authorized_keys-all. No image of
# ours uses it: the TEST/dev image runs sshd.service on its own terms
# (test/dev.bst). Integrity test PD checks that the product takes no SSH.
#
# And, masked, the sockets systemd links statically, which no preset can turn
# off: storage volumes and the factory reset (T247).
#
# And systemd-resolved's answers for this machine's name over LLMNR and mDNS
# turned off (T247).
#
# And systemd's cloud metadata generator masked (task T247): on a machine it
# takes for a cloud's, it would start the metadata socket and a network for
# it, which nothing of ours uses.
#
# And system and configuration extensions shut (task T218, spec 21 section
# 2.7): every sysext and confext unit systemd 261.5 ships masked (the image
# job fails on one that is not), and drop-ins that make systemd-sysext and
# systemd-confext take no image at all if anything still calls them
# (ImagePolicy=~, read from sysext.conf.d and confext.conf.d; the kernel
# argument systemd.image_policy= is not read by them). The masks are in /etc,
# which is built from the signed image at every start (spec 21), so a root
# that once ran cannot remove them for the next start. systemd-stub packs
# unsigned *.sysext.raw and *.confext.raw from the ESP into the initrd; the
# initrd has no systemd-sysext (dracut-rouge.conf), and nothing copies them
# past it. Integrity test PE plants them.
#
# And BlueZ's mpris-proxy ended at once when its session ends: it does not
# always end on SIGTERM, and held the end of a session for its stop timeout
# (T213, T1518); it keeps no state, so it is killed with SIGKILL, which is
# named as a success. It stays enabled (the user preset).
#
# And a temporary folder of its own, named in TMPDIR, for every app that runs
# as a service of a user's manager (app-*.service, T657).
#
# And the folder of the desktop's settings, ~/config/desktop, made at every
# sign-in (T341). And the portal's front end: the
# desktop's name, and a memory limit (T341).
#
# And how long a person's programs have to end, whatever stops them: 5 s
# each, 30 s for all of them together, in place of systemd's 90 s and 120 s
# (T878).
#
# And a setting of PID 1: a higher limit on how often it reads the mount
# table, which held the ESP's mount back for about a second at every boot
# (T096, spec 24 section 12.11).
#
# And what keeps a start from waiting for a graphics card (T1495, spec 24
# section 12.13): status lines on the console only when something fails or
# takes long, no spare text logins, the text prompt after the account
# service, and dm_crypt loaded without waiting for other drivers.
#
# And a bound on the check of the EFI system partition (T308): systemd ships
# systemd-fsck@.service with no time limit, and a check that never ended
# stopped the start before any login. With the drop-in it is stopped after
# 30 s and not tried again in that start; /boot is then absent for that start
# and the journal says so. Integrity tests S2, S3 and S4. And systemd's check
# passes over a start-up partition that stays another system's (T1619). Updates
# test I19.
#
# And a start-up partition shared with Windows is read-only, and holds no
# random seed (T1619).
#
# And the clock service's way to resolved's DNS address shut, so that a
# lookup under way does not hold a shutdown for 5 s (T1193). Integrity test
# CK1.
#
# And the firmware updater's look for a newer catalogue: daily and after a
# start, not hourly (T1508).
#
# And the portal's front end starts with the session (T1536): it offers the
# Secret portal only a moment after it has taken its bus name, so a call that
# wakes it is answered "no such interface".
#
# And a limit on the size of one message on a person's session bus (T1538),
# which takes settings of our own that the bus is started with.
#
# And the two sound servers started with the graphical session, not with the
# person's service manager (T1570): rtkit gives real-time priority only to a
# person who has a session at a screen (polkit, allow_any: no), and PipeWire
# asks once, when it starts a thread. A manager that runs before any session
# (a lingering one, as the TEST image's dev account has) started them refused.
# Sockets still start them for whoever asks first. Not covered: a socket used
# before any session, or a server started again in the minute after a sign-out.
# Integrity test G3.
#
# And rtkit's limits for one person, above what a session's sound asks in one
# window (T1717). Integrity test G3.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/presets

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
# For the check of the session bus's unit below.
- freedesktop-sdk.bst:components/dbus.bst
- freedesktop-sdk.bst:components/grep.bst
# The NvPCR definitions and units that are masked below (T1548).
- freedesktop-sdk.bst:components/systemd.bst
# For the check of rtkit's unit below.
- freedesktop-sdk.bst:components/rtkit.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system-preset" 10-rouge.preset
  - install -Dm644 10-rouge-user.preset "%{install-root}%{indep-libdir}/systemd/user-preset/10-rouge.preset"
  - install -Dm644 rouge-boot-once.conf "%{install-root}%{indep-libdir}/tmpfiles.d/rouge-boot-once.conf"
  - install -Dm644 rouge-fsck-lock.conf "%{install-root}%{indep-libdir}/tmpfiles.d/rouge-fsck-lock.conf"
  # The folders that services watch and no package brings (T2279; the file
  # says why). Integrity test IW1.
  - install -Dm644 rouge-watched-folders.conf "%{install-root}%{indep-libdir}/tmpfiles.d/rouge-watched-folders.conf"
  - install -d "%{install-root}%{datadir}/fwupd/local.d"
  - install -d "%{install-root}%{indep-libdir}/NetworkManager/VPN"
  - install -Dm644 50-rouge-boot-update-signed-only.conf "%{install-root}%{indep-libdir}/systemd/system/systemd-boot-update.service.d/50-rouge-boot-update-signed-only.conf"
  - install -Dm644 50-rouge-no-name-answers.conf "%{install-root}%{indep-libdir}/systemd/resolved.conf.d/50-rouge-no-name-answers.conf"
  - install -Dm644 50-rouge-mpris-proxy-stop.conf "%{install-root}%{indep-libdir}/systemd/user/mpris-proxy.service.d/50-rouge-mpris-proxy-stop.conf"
  - install -Dm644 50-rouge-timesyncd-no-stub.conf "%{install-root}%{indep-libdir}/systemd/system/systemd-timesyncd.service.d/50-rouge-timesyncd-no-stub.conf"
  - install -Dm644 50-rouge-esp-stays-mounted.conf "%{install-root}%{indep-libdir}/systemd/system/boot.automount.d/50-rouge-esp-stays-mounted.conf"
  - install -Dm644 50-rouge-esp-stays-mounted.conf "%{install-root}%{indep-libdir}/systemd/system/efi.automount.d/50-rouge-esp-stays-mounted.conf"
  - install -Dm644 50-rouge-efi-read-only.conf "%{install-root}%{indep-libdir}/systemd/system/efi.mount.d/50-rouge-efi-read-only.conf"
  - install -Dm644 50-rouge-no-seed-beside.conf "%{install-root}%{indep-libdir}/systemd/system/systemd-boot-random-seed.service.d/50-rouge-no-seed-beside.conf"
  - install -Dm644 50-rouge-fwupd-refresh.conf "%{install-root}%{indep-libdir}/systemd/system/fwupd-refresh.timer.d/50-rouge-fwupd-refresh.conf"
  - install -Dm644 50-rouge-user-stop.conf "%{install-root}%{indep-libdir}/systemd/user.conf.d/50-rouge-user-stop.conf"
  - install -Dm644 50-rouge-user-manager-stop.conf "%{install-root}%{indep-libdir}/systemd/system/user@.service.d/50-rouge-user-manager-stop.conf"
  - install -Dm644 50-rouge-session-stop.conf "%{install-root}%{indep-libdir}/systemd/system/session-.scope.d/50-rouge-session-stop.conf"
  - install -Dm644 50-rouge-app-tmp.conf "%{install-root}%{indep-libdir}/systemd/user/app-.service.d/50-rouge-app-tmp.conf"
  # Those folders cleaned by age, a running app's left alone (T2546).
  - install -Dm755 rouge-app-tmp-clean "%{install-root}%{libexecdir}/rouge/app-tmp-clean"
  - install -Dm644 50-rouge-app-tmp-clean.conf "%{install-root}%{indep-libdir}/systemd/user/systemd-tmpfiles-clean.service.d/50-rouge-app-tmp-clean.conf"
  # Those folders emptied after a restart, before any app (T2546).
  - install -Dm644 rouge-app-tmp-empty.conf "%{install-root}%{datadir}/rouge/app-tmp/empty.conf"
  - install -Dm644 rouge-app-tmp-empty.service "%{install-root}%{indep-libdir}/systemd/user/rouge-app-tmp-empty.service"
  - install -d "%{install-root}%{indep-libdir}/systemd/user/basic.target.wants"
  - ln -s ../rouge-app-tmp-empty.service "%{install-root}%{indep-libdir}/systemd/user/basic.target.wants/rouge-app-tmp-empty.service"
  # Our drop-in states the whole command: it must not outlive a change of theirs.
  - |
    grep -qxF 'ExecStart=/usr/bin/dbus-daemon --session --address=systemd: --nofork --nopidfile --systemd-activation --syslog-only' "%{indep-libdir}/systemd/user/dbus.service"
  # Our limit holds because the stock file sets none of its own.
  - |
    grep -qF '<includedir>system.d</includedir>' "%{datadir}/dbus-1/system.conf"
    if grep -qE '^[[:space:]]*<limit name="max_message_size"' "%{datadir}/dbus-1/system.conf"; then exit 1; fi
  - install -Dm644 50-rouge-system-bus-limit.conf "%{install-root}%{datadir}/dbus-1/system.d/rouge-message-size.conf"
  - install -Dm644 session-bus.conf "%{install-root}%{datadir}/rouge/session-bus.conf"
  - install -Dm644 50-rouge-session-bus.conf "%{install-root}%{indep-libdir}/systemd/user/dbus.service.d/50-rouge-session-bus.conf"
  - install -Dm644 50-rouge-portal-front.conf "%{install-root}%{indep-libdir}/systemd/user/xdg-desktop-portal.service.d/50-rouge-portal-front.conf"
  - install -d "%{install-root}%{indep-libdir}/systemd/user/graphical-session.target.wants"
  - ln -s ../xdg-desktop-portal.service "%{install-root}%{indep-libdir}/systemd/user/graphical-session.target.wants/xdg-desktop-portal.service"
  - install -Dm644 50-rouge-desktop-folder.conf "%{install-root}%{datadir}/user-tmpfiles.d/50-rouge-desktop-folder.conf"
  - install -Dm644 50-rouge-no-tpm2-setup.conf "%{install-root}%{indep-libdir}/systemd/system/systemd-tpm2-setup.service.d/50-rouge-no-tpm2-setup.conf"
  # No NvPCRs (T1548): every definition masked, and the two units that would
  # write one off. The initramfs has the same masks (90rouge-tpm2-hwdb).
  - |
    install -d "%{install-root}%{sysconfdir}/nvpcr"
    for f in "%{indep-libdir}"/nvpcr/*.nvpcr; do
      [ -e "$f" ]
      ln -s /dev/null "%{install-root}%{sysconfdir}/nvpcr/${f##*/}"
    done
    for u in systemd-pcrproduct.service systemd-pcrlogin@.service; do
      [ -e "%{indep-libdir}/systemd/system/$u" ]
      install -Dm644 50-rouge-no-nvpcr.conf "%{install-root}%{indep-libdir}/systemd/system/$u.d/50-rouge-no-nvpcr.conf"
    done
  - |
    u="%{install-root}%{indep-libdir}/systemd/user"
    install -d "$u/graphical-session.target.wants"
    for s in pipewire pipewire-pulse; do
      ln -s "../$s.service" "$u/graphical-session.target.wants/$s.service"
    done
  # Our drop-in states the whole command: it must not outlive a change of theirs.
  - |
    grep -qxF 'ExecStart=/usr/libexec/rtkit-daemon' "%{indep-libdir}/systemd/system/rtkit-daemon.service"
  - install -Dm644 50-rouge-rtkit-limits.conf "%{install-root}%{indep-libdir}/systemd/system/rtkit-daemon.service.d/50-rouge-rtkit-limits.conf"
  - install -d "%{install-root}%{sysconfdir}/systemd/system-generators"
  - ln -s /dev/null "%{install-root}%{sysconfdir}/systemd/system-generators/systemd-ssh-generator"
  - ln -s /dev/null "%{install-root}%{sysconfdir}/systemd/system-generators/systemd-imds-generator"
  - |
    install -d "%{install-root}%{sysconfdir}/systemd/system" "%{install-root}%{sysconfdir}/systemd/user"
    ln -s /dev/null "%{install-root}%{sysconfdir}/systemd/user/systemd-storage-fs.socket"
    for u in systemd-storage-block.socket systemd-storage-fs.socket systemd-factory-reset.socket; do
      ln -s /dev/null "%{install-root}%{sysconfdir}/systemd/system/$u"
    done
    for u in systemd-sysext.service systemd-sysext.socket systemd-sysext@.service \
             systemd-sysext-initrd.service systemd-sysext-sysroot.service \
             systemd-confext.service systemd-confext-initrd.service systemd-confext-sysroot.service; do
      ln -s /dev/null "%{install-root}%{sysconfdir}/systemd/system/$u"
    done
  - install -Dm644 50-rouge-sysext-no-images.conf "%{install-root}%{indep-libdir}/systemd/sysext.conf.d/50-rouge-no-images.conf"
  - install -Dm644 50-rouge-confext-no-images.conf "%{install-root}%{indep-libdir}/systemd/confext.conf.d/50-rouge-no-images.conf"
  # Our drop-in states the whole command: it must not outlive a change of theirs.
  - |
    grep -qxE 'ExecStart=(/usr)?/lib/systemd/systemd-fsck %f' "%{indep-libdir}/systemd/system/systemd-fsck@.service"
  - install -Dm755 check-partition "%{install-root}%{libexecdir}/rouge/check-partition"
  - install -Dm644 50-rouge-fsck-limit.conf "%{install-root}%{indep-libdir}/systemd/system/systemd-fsck@.service.d/50-rouge-fsck-limit.conf"
  - install -Dm644 50-rouge-mount-rate-limit.conf "%{install-root}%{indep-libdir}/systemd/system.conf.d/50-rouge-mount-rate-limit.conf"
  - install -Dm644 50-rouge-quiet-console.conf "%{install-root}%{indep-libdir}/systemd/system.conf.d/50-rouge-quiet-console.conf"
  - install -Dm644 50-rouge-no-spare-text-logins.conf "%{install-root}%{indep-libdir}/systemd/logind.conf.d/50-rouge-no-spare-text-logins.conf"
  - install -Dm644 50-rouge-prompt-after-accounts.conf "%{install-root}%{indep-libdir}/systemd/system/getty@.service.d/50-rouge-prompt-after-accounts.conf"
  - install -Dm644 50-rouge-prompt-after-accounts.conf "%{install-root}%{indep-libdir}/systemd/system/serial-getty@.service.d/50-rouge-prompt-after-accounts.conf"
  - install -Dm644 50-rouge-dm-crypt.conf "%{install-root}%{indep-libdir}/modprobe.d/50-rouge-dm-crypt.conf"
