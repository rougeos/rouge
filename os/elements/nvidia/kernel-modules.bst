# Nvidia's open GPU kernel modules (nvidia, nvidia-modeset, nvidia-drm,
# nvidia-uvm), built from source against our kernel (kernel/linux.bst).
# For now in the TEST image only, on x86_64, which is the lab's image
# (spec 28); the product's Nvidia image (D142) is not built yet.
#
# Built unsigned, like every module of our kernel: the sealing step signs
# every .ko under /usr/lib/modules/<version>, these included, with the
# module key (os/tools/seal-image, spec 08 section 7.1).
#
# Our kernel element does not install a kernel build tree. This element
# stages the same kernel source, takes the configuration the kernel was
# built with (/usr/lib/modules/<version>/config), checks that the same
# toolchain gives the same configuration back, and runs `make
# modules_prepare`, with the kernel's own Module.symvers (installed beside
# the relink kit, never in the image). The kernel has no MODVERSIONS, so a
# module carries no symbol checksums; what ties the modules to the exact
# kernel is the version string (vermagic), checked here against the
# kernel's own modules, and the symbols, checked by modpost against
# Module.symvers and again with depmod against the kernel's System.map and
# its modules. A kernel update rebuilds this element, because it depends
# on the kernel.
kind: manual

build-depends:
- kernel/linux.bst
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/bison.bst
- freedesktop-sdk.bst:components/flex.bst
- freedesktop-sdk.bst:components/bc.bst
- freedesktop-sdk.bst:components/kmod.bst
- freedesktop-sdk.bst:components/pahole.bst
- freedesktop-sdk.bst:components/python3.bst
- freedesktop-sdk.bst:components/rsync.bst
- freedesktop-sdk.bst:components/rust.bst
- freedesktop-sdk.bst:components/rust-bindgen.bst
- freedesktop-sdk.bst:components/rust-src.bst
- freedesktop-sdk.bst:components/util-linux.bst
- freedesktop-sdk.bst:components/openssl.bst
- freedesktop-sdk.bst:components/findutils.bst

# depmod, for the integration command below, wherever these modules are
# staged.
runtime-depends:
- freedesktop-sdk.bst:components/kmod.bst

sources:
# The same kernel source as kernel/linux.bst (same alias and ref, so the
# same source key).
- kind: git_repo
  url: kernel:linux/kernel/git/stable/linux.git
  track: v*
  exclude:
  - '*-rc*'
  ref: v7.3.8-0-g5c986616994475d0e5f56f22dfddd2fadcd2c07b
  directory: linux
# Release 620.85.02 (2026-12-02). Blackwell (RTX 50 series) is supported
# by the open modules only (Nvidia's README for 620.85.02, chapter
# "Open Linux Kernel Modules"). Dual MIT/GPL-2.0 licensed.
- kind: git_repo
  url: github:NVIDIA/open-gpu-kernel-modules.git
  track: '620.*'
  ref: 620.85.02-0-gf6913565e860631c94879f463d0f3e0a7e7da9e2
  directory: nvidia

environment:
  ARCH: '%{kernel_arch}'
  KBUILD_BUILD_TIMESTAMP: 'Thu Nov 10 15:00:00 UTC 2011'
  KBUILD_BUILD_USER: 'rouge'
  MAXJOBS: "%{max-jobs}"

environment-nocache:
- MAXJOBS

variables:
  kernel_arch: '%{arch}'
  optimize-debug: False
  strip-binaries: ''
  (?):
  - arch == "aarch64":
      kernel_arch: arm64

config:
  install-commands:
  - |
    set -e
    rel=$(ls %{indep-libdir}/modules)
    [ "$(echo "${rel}" | wc -l)" = 1 ]
    kmods="%{indep-libdir}/modules/${rel}"
    kit="%{prefix}/src/rouge-kernel-relink/${rel}"

    # The kernel tree, prepared for external modules, from the kernel's own
    # configuration. olddefconfig must change nothing: a different
    # toolchain would show here (compiler, Rust and pahole versions are in
    # the configuration).
    cd linux
    cp "${kmods}/config" .config
    make -j1 olddefconfig
    cmp .config "${kmods}/config" || { diff "${kmods}/config" .config | head -40; echo "the configuration differs from the kernel's" >&2; exit 1; }
    [ "$(make -s kernelrelease)" = "${rel}" ] || { echo "kernel release $(make -s kernelrelease), image has ${rel}" >&2; exit 1; }
    make -j"${MAXJOBS}" modules_prepare
    # Nvidia's build refuses to run without it, and its configuration tests
    # read it to learn which symbols the kernel exports.
    cp "${kit}/Module.symvers" Module.symvers
    cd ..

    # Nvidia's modules.
    # BuildStream's default compiler and linker flags are for user space;
    # Nvidia's makefiles pass LDFLAGS straight to ld, which refuses
    # "-Wl,-z,relro,-z,now". The modules get only their own flags.
    # Bit for bit (D10): Nvidia's makefiles (utils.mk) write the build
    # user, host and time into each module's identification string
    # ("Release Build (user@host) <date>"). They get the same fixed values
    # as the kernel (KBUILD_BUILD_USER, KBUILD_BUILD_TIMESTAMP).
    env -u CFLAGS -u CXXFLAGS -u CPPFLAGS -u LDFLAGS \
      make -C nvidia -j"${MAXJOBS}" modules SYSSRC="$(pwd)/linux" \
        NV_BUILD_USER="${KBUILD_BUILD_USER}" NV_BUILD_HOST=rouge \
        DATE="echo ${KBUILD_BUILD_TIMESTAMP}"
    # The identification string as built, for the record.
    strings nvidia/kernel-open/nvidia.ko | grep 'nvidia id:' || echo 'no identification string found'

    dest="%{install-root}${kmods}/extra"
    install -d "${dest}"
    for m in nvidia nvidia-modeset nvidia-drm nvidia-uvm; do
      install -m644 "nvidia/kernel-open/${m}.ko" "${dest}/${m}.ko"
      strip --strip-debug "${dest}/${m}.ko"
    done

    # Tied to this exact kernel: the same vermagic as the kernel's modules.
    want=$(modinfo -F vermagic "$(find "${kmods}/kernel" -name '*.ko' | sort | sed -n 1p)")
    for m in "${dest}"/*.ko; do
      got=$(modinfo -F vermagic "${m}")
      echo "$(basename "${m}"): vermagic ${got}"
      [ "${got}" = "${want}" ] || { echo "vermagic differs from the kernel's (${want})" >&2; exit 1; }
    done

    # Every symbol the modules need must exist in the kernel or in a module
    # of the image, checked once more as the image will load them.
    # (depmod -b looks under BASE/lib/modules.)
    t=$(mktemp -d)
    mkdir -p "${t}/lib/modules"
    cp -a "${kmods}" "${t}/lib/modules/"
    cp -a "${dest}" "${t}/lib/modules/${rel}/"
    depmod -b "${t}" -e -F "${kit}/tree/System.map" -n "${rel}" > /dev/null 2> depmod.log || { cat depmod.log; exit 1; }
    cat depmod.log
    if grep -qi 'unknown symbol' depmod.log; then echo "a module needs a symbol the kernel does not export" >&2; exit 1; fi
    depmod -b "${t}" "${rel}"
    grep -E '^extra/nvidia' "${t}/lib/modules/${rel}/modules.dep"
    rm -rf "${t}"
    ls -la "${dest}"
    install -Dm644 nvidia/COPYING "%{install-root}%{datadir}/licenses/nvidia-open-gpu-kernel-modules/COPYING"

public:
  bst:
    # The kernel's module index (modules.dep and the others) is written by
    # the kernel element; it is rebuilt here, in the composed image, so that
    # it lists these modules too.
    integration-commands:
    - depmod -a "$(ls %{indep-libdir}/modules)"
