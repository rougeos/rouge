# Apple Silicon U-Boot payload (build-only) for the T261 Stage-2 ESP bundle
# (T1874). Built unpatched from audited upstream aurora-silicon/u-boot
# (apple_m1_defconfig, CONFIG_NO_NET=y; audit in
# hardware/apple/docs/uboot-audit.md).
#
# Never enters the runtime image directly: variants/apple/esp-bundle.bst
# build-depends on this element to assemble bundle.bin and copies its license
# texts into /usr/share/licenses/rouge-esp-bundle-apple/u-boot/.
kind: manual

sources:
- kind: git_repo
  url: github:aurora-silicon/u-boot.git
  track: main
  ref: 0a7f04607de6435dd3ccbd2a66d660b2daab7660

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/bc.bst
- freedesktop-sdk.bst:components/bison.bst
- freedesktop-sdk.bst:components/dtc.bst
- freedesktop-sdk.bst:components/flex.bst
- freedesktop-sdk.bst:components/gnutls.bst
- freedesktop-sdk.bst:components/gzip.bst
- freedesktop-sdk.bst:components/openssl.bst
- freedesktop-sdk.bst:components/python3.bst
- freedesktop-sdk.bst:components/python3-setuptools.bst
- freedesktop-sdk.bst:components/swig.bst
- freedesktop-sdk.bst:components/util-linux-libs.bst

environment:
  MAXJOBS: '%{max-jobs}'
  SOURCE_DATE_EPOCH: '1320937200'
  KBUILD_BUILD_TIMESTAMP: 'Thu Nov 10 15:00:00 UTC 2011'
  KBUILD_BUILD_USER: 'rouge'
  KBUILD_BUILD_HOST: 'rouge'
  LOCALVERSION: ''

environment-nocache:
- MAXJOBS

variables:
  strip-binaries: ''
  stagedir: '/usr/lib/rouge-boot/apple'
  licensedir: '%{datadir}/licenses/rouge-esp-bundle-apple/u-boot'

config:
  build-commands:
  - |
    set -eu
    make apple_m1_defconfig
    scripts/config --disable LOCALVERSION_AUTO
    make olddefconfig
    make -j"${MAXJOBS}" u-boot-nodtb.bin
    python3 -I -B - u-boot-nodtb.bin <<'PY'
    import sys
    data = open(sys.argv[1], "rb").read()
    assert len(data) > 0x40, f"u-boot-nodtb.bin too small ({len(data)})"
    assert data[0x38:0x3c] == b"ARMd", f"missing arm64 magic: {data[0x38:0x3c]!r}"
    PY
    gzip -9 -n -c u-boot-nodtb.bin > u-boot-nodtb.bin.gz

  install-commands:
  - install -Dm644 u-boot-nodtb.bin "%{install-root}%{stagedir}/u-boot-nodtb.bin"
  - install -Dm644 u-boot-nodtb.bin.gz "%{install-root}%{stagedir}/u-boot-nodtb.bin.gz"
  - install -Dm644 COPYING "%{install-root}%{licensedir}/COPYING"
  - |
    set -eu
    for f in Licenses/*; do
      [ -f "$f" ] || continue
      install -Dm644 "$f" "%{install-root}%{licensedir}/$f"
    done
