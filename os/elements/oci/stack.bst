# What goes into the image's root filesystem.
#
# The integration commands lay out the root the way bootc expects;
# adapted from gnome-build-meta oci/gnomeos/stack.bst and Dakota
# oci/layers/bluefin-stack.bst (both MIT License).
kind: stack

depends:
- rouge/system.bst
- rouge/initramfs.bst

public:
  bst:
    integration-commands:
    - rm -rf /boot /run /home /root /opt /mnt /srv /var /ostree /usr/local /media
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
