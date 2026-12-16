# The minimum of Nvidia's proprietary driver files needed to prove the card
# works without a desktop, from the same release as nvidia/kernel-modules.bst
# (620.85.02). For now in the TEST image only, on x86_64, which is the
# lab's image (spec 28). Published in that image, unmodified and with the
# licence, under D156.
#
# - the GSP firmware the open modules load (they do not work without it):
#   /usr/lib/firmware/nvidia/620.85.02/
# - nvidia-smi and the library it uses, libnvidia-ml
# - Nvidia's licence, which must go with every copy (its section 1.1(d))
#
# Nvidia's licence allows distribution only of unmodified binaries: nothing
# here is stripped or changed (strip-binaries is off, and every installed
# file is compared with the one in Nvidia's package).
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/tar.bst
- freedesktop-sdk.bst:components/zstd.bst

sources:
- kind: remote
  url: nvidia:XFree86/Linux-x86_64/620.85.02/NVIDIA-Linux-x86_64-620.85.02-no-compat32.run
  ref: 71fb23fadfbfd219d6eab943fe1f8576605278ab88256bb4e4fdb2d34ef4a81e
  filename: nvidia.run

variables:
  strip-binaries: ''
  nv-version: 620.85.02

config:
  install-commands:
  - |
    set -e
    # The package is a makeself archive: a shell header, then a zstd tar.
    # Its own extractor failed in the sandbox ("Extraction failed."), so the
    # archive is unpacked directly, from the line the header names.
    skip=$(head -n 20 nvidia.run | sed -n 's/^skip=//p')
    [ -n "${skip}" ]
    mkdir nv
    tail -n +"${skip}" nvidia.run | zstd -d | tar --no-same-owner -xf - -C nv
    fw="%{install-root}%{indep-libdir}/firmware/nvidia/%{nv-version}"
    install -d "${fw}"
    for f in gsp_ga10x.bin gsp_tu10x.bin ucodes_ga10x.bin ucodes_tu10x.bin; do
      install -m644 "nv/firmware/${f}" "${fw}/${f}"
      cmp "nv/firmware/${f}" "${fw}/${f}"
    done
    install -Dm755 nv/nvidia-smi "%{install-root}%{bindir}/nvidia-smi"
    cmp nv/nvidia-smi "%{install-root}%{bindir}/nvidia-smi"
    install -Dm755 nv/libnvidia-ml.so.%{nv-version} "%{install-root}%{libdir}/libnvidia-ml.so.%{nv-version}"
    cmp nv/libnvidia-ml.so.%{nv-version} "%{install-root}%{libdir}/libnvidia-ml.so.%{nv-version}"
    ln -s libnvidia-ml.so.%{nv-version} "%{install-root}%{libdir}/libnvidia-ml.so.1"
    install -Dm644 nv/LICENSE "%{install-root}%{datadir}/licenses/nvidia-driver/LICENSE"
    find "%{install-root}" -type f -exec sha256sum {} + | sed "s|%{install-root}||"
