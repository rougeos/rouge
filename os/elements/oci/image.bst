# The bootc OCI image, as an OCI layout directory with one layer.
# Adapted from gnome-build-meta oci/gnomeos/image.bst (MIT License).
kind: script

build-depends:
- freedesktop-sdk.bst:components/fakecap.bst
- freedesktop-sdk.bst:components/oci-builder.bst
- freedesktop-sdk.bst:vm/prepare-image.bst
- rouge/oci-tools.bst
- oci/init-scripts.bst
- filename: oci/filesystem.bst
  config:
    location: /layer

environment:
  LD_PRELOAD: /usr/libexec/fakecap/fakecap.so
  FAKECAP_DB: /fakecap

variables:
  sysroot-seed: 8a0d1f5e-2c4b-4e7a-9d36-5b1c7e9f0a42
  image-version: '0.1'

config:
  commands:
  - mkdir /fakecap
  - |
    prepare-image.sh \
       --sysroot /layer \
       --initscripts /initial_scripts \
       --seed "%{sysroot-seed}" \
       --noroot --noboot >/dev/null
  - systemd-sysusers --root /layer
  # Identity. A placeholder until the product name is final.
  - |
    rm -f /layer/etc/os-release /layer/usr/lib/os-release
    cat > /layer/usr/lib/os-release <<EOF
    NAME="Rouge"
    ID=rouge
    PRETTY_NAME="Rouge %{image-version} (development)"
    VERSION_ID=%{image-version}
    VARIANT_ID=base
    DEFAULT_HOSTNAME=rouge
    EOF
    ln -s ../usr/lib/os-release /layer/etc/os-release
  # bootc images must ship /etc only, never /usr/etc.
  - test ! -e /layer/usr/etc
  - |
    cd "%{install-root}"
    build-oci <<EOF
    mode: oci
    gzip: disabled
    images:
    - os: linux
      architecture: "%{go-arch}"
      layer: /layer
      comment: "Rouge base"
      config:
        Labels:
          'containers.bootc': '1'
          'org.opencontainers.image.title': 'Rouge'
          'org.opencontainers.image.version': '%{image-version}'
    EOF
  # build-oci leaves out the tar end-of-archive marker, which bootc's
  # composefs import rejects; rewrite the layer (see the script).
  - python3 %{libexecdir}/rouge/normalize-layers "%{install-root}"
