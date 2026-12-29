# What goes into the image's root filesystem.
#
# The integration commands lay out the root the way bootc expects;
# adapted from gnome-build-meta oci/gnomeos/stack.bst and Dakota
# oci/layers/bluefin-stack.bst (both MIT License).
kind: stack

depends:
- rouge/system.bst
- rouge/initramfs.bst
# Answers org.freedesktop.Flatpak for each person, in place of the helper that
# rouge/flatpak.bst leaves out (T2355, D457).
- services/environments/environments.bst

# A hardware variant's own elements other than its kernel, which
# rouge/system.bst takes (os/docs/hardware-variant.md).
(?):
- variant == "pages16k":
    depends:
      (>):
      - variants/pages16k/stack.bst
- variant == "apple":
    depends:
      (>):
      - variants/apple/stack.bst

public:
  bst:
    integration-commands:
    - rm -rf /boot /efi /run /home /root /opt /mnt /srv /var /ostree /usr/local /media
    # CUPS's own entry, "Manage Printing", opens its web page with htmlview,
    # which is not in the image: an app that starts nothing (T694). It
    # declares no kind of file, so the MIME cache built before this is the
    # same without it; os/tools/desktop-entries-check compares the two. No
    # -f: when freedesktop-sdk stops shipping the file, this line goes.
    - rm /usr/share/applications/cups.desktop
    # avahi's sample announcements of SSH and SFTP: the mDNS responder would
    # tell the network of a server the image does not run (T247). No -f, as
    # above.
    - rm /etc/avahi/services/ssh.service /etc/avahi/services/sftp-ssh.service
    # Files that nothing in the image reads or runs (task T322). Each `rm`
    # is without -f, so a file that moves or goes upstream fails the build.
    # os/tools/image-absent, run by the lint job in every image, lists what
    # stays out and what must still be there.
    #
    # OpenCL: Mesa's implementation (Rusticl), the compiler and libraries
    # only it loads, and its .icd file, so that the OpenCL loader (kept)
    # finds no entry that names a missing library. LLVM itself stays: the
    # graphics drivers use it. Flatpak apps and containers bring their own.
    - rm -r %{libdir}/GL/default/lib/OpenCL %{libdir}/GL/default/share/clc
    - rm -r %{libdir}/GL/default/lib/*-linux-gnu/clang
    - rm %{libdir}/GL/default/OpenCL %{libdir}/GL/OpenCL/vendors
    - rm %{libdir}/GL/default/lib/libRusticlOpenCL.so*
    - rm %{libdir}/GL/default/lib/libclang-cpp.so* %{libdir}/GL/default/lib/libLLVMSPIRVLib.so*
    - ldconfig
    # Ghostscript's interpreters for PCL and XPS: CUPS's filters use gs.
    - rm %{bindir}/gpcl6 %{bindir}/gxps
    - rm %{bindir}/podman-remote %{bindir}/xgettext
    # fwupd's test programs, their data and the remote that names them.
    - rm -r %{prefix}/libexec/installed-tests %{datadir}/installed-tests
    - rm %{datadir}/fwupd/remotes.d/fwupd-tests.conf
    # GStreamer's Spotify source: nothing names it.
    - rm %{libdir}/gstreamer-1.0/libgstspotify.so
    # Python's bytecode for -O and -OO, which nothing here is run with; the
    # plain .pyc files stay.
    - find %{prefix} -name '*.opt-[12].pyc' -delete
    # /efi: where systemd mounts the start-up partition on a computer whose
    # boot images have a partition of their own, which is then at /boot (T1619).
    # Elsewhere it stays empty, as it always was in the image (freedesktop-sdk's
    # vm/base-filesystem.bst makes it), and the start-up partition is at /boot.
    - mkdir /boot /efi /run /sysroot /var /var/tmp
    # Relative targets: bootc container lint rejects absolute ones.
    # /home is a real directory: the users' subvolume (@homes) is mounted
    # there at boot (os/files/bootc/rouge-data-mounts).
    - mkdir /home
    - ln -sT var/roothome /root
    - ln -sT var/opt /opt
    - ln -sT var/mnt /mnt
    - ln -sT var/srv /srv
    - ln -sT run/media /media
    - ln -sT ../var/usrlocal /usr/local
    - ln -sT sysroot/ostree /ostree
    - touch /etc/machine-id
