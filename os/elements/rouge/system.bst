# Everything in the OS image except the initramfs.
#
# Starts from freedesktop-sdk 26.08.6's example desktop (vm/desktop/deps.bst)
# minus Weston and its config and open-iscsi (no network block storage on
# a desktop; it enabled units that waited for the network at boot, spec 24
# section 12), minus seatd (logind is the only owner of seats and devices,
# T140) and gamemode's daemon (it changes the processor governor and the
# split-lock protection behind our own power and priority rules, T140),
# plus bootc, and with our own Flatpak and portal frontend in place of its
# own (rouge/flatpak.bst). Every freedesktop-sdk element listed here is its
# own and unmodified, so it comes from its public cache.
kind: stack

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/apparmor-profiles.bst
- freedesktop-sdk.bst:components/apparmor.bst
- freedesktop-sdk.bst:components/bash-completion.bst
- freedesktop-sdk.bst:components/bash-config.bst
- freedesktop-sdk.bst:components/btrfs-progs.bst
- freedesktop-sdk.bst:components/ccid.bst
# CUPS and its filters: freedesktop-sdk's components/cups-daemon.bst less
# the printer database (foomatic-db), 97 MB of XML and PPD files that CUPS
# does not offer (T322). Printing (Q157) brings it back with one line here,
# wired to CUPS then.
- freedesktop-sdk.bst:components/cups-daemon-only.bst
- freedesktop-sdk.bst:components/cups-filters.bst
- freedesktop-sdk.bst:components/dbus.bst
# update-desktop-database (T564): its integration command builds
# /usr/share/applications/mimeinfo.cache when the image is composed, the
# way shared-mime-info's builds mime.cache, so that GIO finds the apps
# that declare a kind of file; Flatpak's trigger runs it over a person's
# exported entries after each install (os/docs/desktop-entries.md).
- freedesktop-sdk.bst:components/desktop-file-utils.bst
- freedesktop-sdk.bst:components/dmidecode.bst
- freedesktop-sdk.bst:components/dosfstools.bst
- freedesktop-sdk.bst:components/dracut.bst
- freedesktop-sdk.bst:components/exfat-progs.bst
- freedesktop-sdk.bst:components/f2fs-tools.bst
- freedesktop-sdk.bst:components/fscrypt.bst
- freedesktop-sdk.bst:components/fwupd.bst
- freedesktop-sdk.bst:components/gnupg.bst
- freedesktop-sdk.bst:components/hosts.bst
- freedesktop-sdk.bst:components/iio-sensor-proxy.bst
- freedesktop-sdk.bst:components/iproute2.bst
- freedesktop-sdk.bst:components/iptables.bst
- freedesktop-sdk.bst:components/linux-pam.bst
- freedesktop-sdk.bst:components/openssh-systemd.bst
- freedesktop-sdk.bst:components/os-release.bst
- freedesktop-sdk.bst:components/pcsc-lite.bst
- freedesktop-sdk.bst:components/pinentry-ncurses.bst
- freedesktop-sdk.bst:components/podman.bst
- freedesktop-sdk.bst:components/polkit.bst
- freedesktop-sdk.bst:components/shadow.bst
- freedesktop-sdk.bst:components/sof-firmware.bst
- freedesktop-sdk.bst:components/sudo.bst
- freedesktop-sdk.bst:components/systemd.bst
- freedesktop-sdk.bst:components/tpm2-pkcs11.bst
- freedesktop-sdk.bst:components/tpm2-tools.bst
- freedesktop-sdk.bst:components/tzdata.bst
- freedesktop-sdk.bst:components/udisks.bst
- freedesktop-sdk.bst:components/upower.bst
- freedesktop-sdk.bst:components/usbutils.bst
- freedesktop-sdk.bst:components/util-linux-full.bst
- freedesktop-sdk.bst:components/wireless-regdb-bin.bst
- freedesktop-sdk.bst:components/wpa-supplicant.bst
- freedesktop-sdk.bst:components/xwayland.bst
- freedesktop-sdk.bst:platform.bst
- freedesktop-sdk.bst:vm/base-filesystem.bst
- freedesktop-sdk.bst:vm/config/journald.bst
- freedesktop-sdk.bst:vm/config/pipewire.bst
- freedesktop-sdk.bst:vm/config/resolved.bst
- freedesktop-sdk.bst:vm/config/sudo.bst
- freedesktop-sdk.bst:vm/config/useradd-default.bst
- freedesktop-sdk.bst:vm/mesa-default.bst
- rouge/bootc.bst
- rouge/bootc-config.bst
# After a kernel stop: restart after 10 s, keep the crash log (D157).
- rouge/crash-logs.bst
# Controllers and headsets for whoever is signed in, and no virtual keyboard.
- rouge/game-controllers.bst
# Flatpak with our patch (D108), its portal frontend, and how it is set up
# for installations in the users' folders (spec 03); they replace
# freedesktop-sdk's components/flatpak.bst and xdg-desktop-portal.bst.
- rouge/flatpak.bst
# Written over freedesktop-sdk's own loader (T2351).
- rouge/start-up-loader.bst
- rouge/flatpak-config.bst
- rouge/xdg-desktop-portal.bst
# What lets one X11 app run on an X server of its own (D118, D196; task
# T919), beside freedesktop-sdk's Xwayland above.
- rouge/xwayland-satellite.bst
# freedesktop-sdk's linux-firmware less the files that no driver of the
# kernel in the image can ask for (rouge/firmware.bst).
- rouge/firmware.bst
- rouge/machine-area.bst
# Room for the partition's metadata, made once (os/metadata-room/README.md).
- rouge/metadata-room.bst
# The computer's language, keyboard, time zone and name (T863).
- rouge/computer.bst
# Paired Bluetooth devices, kept in that area (T896).
- rouge/bluetooth.bst
# UPower does not set the keyboard's light (T896).
- rouge/upower-config.bst
# NetworkManager, with its saved networks in that area (T897).
- rouge/network.bst
# systemd-networkd's settings for cables; not started yet (D461).
- rouge/networkd.bst
# What may wake the computer, and a record of each sleep (D166).
- rouge/sleep.bst
- rouge/idle-guard.bst
# Compressed swap (zram) and the session's layout under pressure (T085).
- rouge/memory.bst
# The memory guard (T1308): watches, and pauses nothing by itself
# (rouge/memory-pausing.bst).
- rouge/memory-guard.bst
# The network and names of each person's apps and containers (T2143).
- rouge/person-net.bst
# Kernel settings that keep running programs apart.
- rouge/hardening.bst
# The sound server's settings of ours (T1740).
- rouge/sound.bst
# What is done while a game is in front (T1955).
- rouge/game-mode.bst
# The graphics card for a container that asks (spec 37, T1562).
- rouge/gpu-cdi.bst
# The screen of a computer that cannot start (T1540).
- rouge/cannot-start.bst
- rouge/presets.bst
# The font preferences (T373): Noto for each script, the Han variant by the
# text's language (os/docs/fonts.md).
- rouge/fonts.bst
# The fonts they name, freedesktop-sdk's as they come (T172, D262): Noto CJK
# for Chinese and Korean, with the Japanese and the Traditional shapes in the
# same files, and Noto for the rest. Noto CJK alone would draw English,
# French, Spanish, Portuguese and Italian too, for it has Latin letters. The
# weights are in os/docs/fonts.md.
- freedesktop-sdk.bst:components/noto-cjk.bst
- freedesktop-sdk.bst:components/noto-fonts.bst
# And their SemiBold, which that leaves out (T374).
- rouge/noto-semibold.bst
# Two regions that freedesktop-sdk's locales lack (T172).
- rouge/locales-left-out.bst
# The kinds of file that no app opens by a click: the refusing entry, its
# program, and the image's list of defaults, derived from the MIME database
# when the image is composed (T576, os/docs/desktop-entries.md).
- rouge/not-opened.bst
# The one update command (rouge-update, T262).
- rouge/update.bst
# Outside a sandbox only the system's programs run (D413, T276); log only.
- rouge/system-programs.bst
# The account service (spec 26).
- rouge/accounts.bst
# The "is it really you?" actions that apps may ask about (T2530).
- rouge/auth-actions.bst

(?):
# The kernel: freedesktop-sdk's own (from its public cache), or ours with
# signed modules (kernel/linux.bst), unless the hardware variant brings its
# own (os/docs/hardware-variant.md; the same list in rouge/firmware.bst and
# rouge/seal-tools.bst, and a variant's config element in rouge/initramfs.bst).
- kernel == "fdsdk" and variant not in ["pages16k", "apple"]:
    depends:
      (>):
      - freedesktop-sdk.bst:components/linux.bst
- kernel == "rouge" and variant not in ["pages16k", "apple"]:
    depends:
      (>):
      - kernel/linux.bst
      # The kernel's license texts (T1730), an element of their own.
      - rouge/kernel-licenses.bst
- variant == "pages16k":
    depends:
      (>):
      - variants/pages16k/kernel.bst
      - rouge/kernel-licenses.bst
- variant == "apple":
    depends:
      (>):
      - variants/apple/kernel.bst
      - variants/apple/kernel-licenses.bst
