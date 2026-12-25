# What goes into the image's root filesystem.
#
# The integration commands lay out the root the way bootc expects;
# adapted from gnome-build-meta oci/gnomeos/stack.bst and Dakota
# oci/layers/bluefin-stack.bst (both MIT License).
kind: stack

depends:
- rouge/system.bst
- rouge/initramfs.bst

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
    - rm -rf /boot /run /home /root /opt /mnt /srv /var /ostree /usr/local /media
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
    - mkdir /boot /run /sysroot /var /var/tmp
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
