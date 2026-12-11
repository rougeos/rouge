# Our kernel: freedesktop-sdk's kernel (same source, same configuration
# scripts, same build commands), with our own module-signing certificate,
# every module signed, and signature enforcement built in. Used when the
# project option kernel=rouge is set.
#
# Adapted from freedesktop-sdk elements/components/linux.bst at tag
# freedesktop-sdk-26.08.6 (MIT License, Copyright the Freedesktop-SDK
# Developers). Its configuration scripts are not copied: the second source
# checks out freedesktop-sdk at the junction's commit and they are used from
# there. Changes: the certificate is generated here, modules are signed
# here, MODULE_SIG_FORCE is on, BuildStream's stripping is off (it would
# strip the signatures), kernel headers and vmlinux are not installed, and
# the riscv-only patch is not applied.
#
# THROWAWAY TEST KEY. The signing key is generated inside this element's
# build sandbox, in /tmp (outside the build directory, so it is never in a
# cached build tree), used to sign the modules, and deleted before the
# element finishes. Only the public certificate is in the artifact, so the
# artifact holds no secret and may be cached. Nothing can be signed with the
# key afterwards: a module built later (Nvidia's) cannot be signed for this
# kernel. Real module signing is a separate step with a key held elsewhere
# (spec 21 section 6).
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/bison.bst
- freedesktop-sdk.bst:components/cpio.bst
- freedesktop-sdk.bst:components/flex.bst
- freedesktop-sdk.bst:components/bc.bst
- freedesktop-sdk.bst:components/gzip.bst
- freedesktop-sdk.bst:components/pahole.bst
- freedesktop-sdk.bst:components/python3.bst
- freedesktop-sdk.bst:components/rsync.bst
- freedesktop-sdk.bst:components/rust.bst
- freedesktop-sdk.bst:components/rust-bindgen.bst
- freedesktop-sdk.bst:components/rust-src.bst
- freedesktop-sdk.bst:components/util-linux.bst
- freedesktop-sdk.bst:components/zstd.bst
- freedesktop-sdk.bst:components/xz.bst
- freedesktop-sdk.bst:components/openssl.bst
- freedesktop-sdk.bst:components/sign-file.bst
- freedesktop-sdk.bst:components/findutils.bst
- kernel/cert-link.bst

sources:
- kind: git_repo
  url: kernel:linux/kernel/git/stable/linux.git
  track: v*
  exclude:
  - '*-rc*'
  ref: v7.3.7-0-gc75c928bb4af01748aa107d9fb254e7ac79c49a9
- kind: git_repo
  url: gitlab:freedesktop-sdk/freedesktop-sdk.git
  ref: freedesktop-sdk-26.08.6-0-gc5c56bafc5ffd18a979e91622533d0b6bc1b9406
  directory: .fdsdk

environment:
  ARCH: '%{kernel_arch}'
  KBUILD_BUILD_TIMESTAMP: 'Thu Nov 10 15:00:00 UTC 2011'
  KBUILD_BUILD_USER: 'rouge'
  MAXJOBS: "%{max-jobs}"

environment-nocache:
- MAXJOBS

variables:
  kernel_arch: '%{arch}'
  image-name: '$(make -s image_name)'
  optimize-debug: False
  strip-binaries: ''
  keydir: /tmp/rouge-module-key
  (?):
  - arch == "aarch64":
      kernel_arch: arm64

config:
  # One command from key to signed modules: the key lives in /tmp, which is
  # not kept between commands, and never in the build directory.
  install-commands:
  - |
    set -e
    trap 'rm -rf %{keydir}' EXIT

    # The throwaway key and certificate. fdsdk-config.sh turns module
    # signing on when /keys/linux-module-cert.crt exists: a link to the
    # certificate made here (kernel/cert-link.bst).
    mkdir -p %{keydir}
    chmod 700 %{keydir}
    openssl req -new -nodes -utf8 -sha512 -days 3650 -batch -x509 \
      -newkey rsa:4096 -subj "/CN=Rouge throwaway module signing TEST key/" \
      -addext "keyUsage=digitalSignature" -addext "extendedKeyUsage=codeSigning" \
      -keyout %{keydir}/key.pem -out %{keydir}/cert.pem 2>/dev/null
    openssl x509 -in /keys/linux-module-cert.crt -outform DER -out %{keydir}/cert.der
    openssl x509 -in /keys/linux-module-cert.crt -noout -subject -dates -fingerprint -sha256

    # Configure: freedesktop-sdk's scripts, then ours.
    make defconfig
    . .fdsdk/files/linux/config-utils.sh
    rm -f expected-configs
    . .fdsdk/files/linux/fdsdk-config.sh "%{arch}"
    # Refuse any module without a valid signature, whatever the command
    # line says (spec 21 section 2.4).
    enable MODULE_SIG_FORCE
    make -j1 olddefconfig
    missing_configs=0
    for config in $(cat expected-configs); do
      if ! has "${config}"; then
        echo "Missing ${config}" 1>&2
        missing_configs=1
      fi
    done
    [ "${missing_configs}" = 0 ]
    grep -E '^CONFIG_(MODULE_SIG|MODULE_SIG_FORCE|MODULE_SIG_SHA512|MODULE_SIG_HASH|SECURITY_LOCKDOWN_LSM|SECURITY_LOCKDOWN_LSM_EARLY|SYSTEM_TRUSTED_KEYS|MODULE_COMPRESS_[A-Z]+)=' .config

    # Build and install.
    make -j"${MAXJOBS}"
    release=$(make -s kernelrelease)
    install -Dm644 "%{image-name}" "%{install-root}%{indep-libdir}/modules/${release}/vmlinuz"
    install -Dm644 .config "%{install-root}%{indep-libdir}/modules/${release}/config"
    ZSTD_CLEVEL=19 make -j1 INSTALL_MOD_PATH="%{install-root}%{prefix}" INSTALL_MOD_STRIP=1 modules_install
    rm -f "%{install-root}%{indep-libdir}/modules/${release}/build"
    if [ "%{arch}" = aarch64 ]; then
      make -j1 INSTALL_DTBS_PATH="%{install-root}%{indep-libdir}/modules/${release}/dtbs" dtbs_install
    fi

    # Sign every module with the throwaway key.
    count=0
    while IFS= read -r -d '' mod; do
      case "${mod}" in
        *.ko.zst) zstd -q -d --rm "${mod}"; ko="${mod%.zst}" ;;
        *.ko.xz) xz -d "${mod}"; ko="${mod%.xz}" ;;
        *) ko="${mod}" ;;
      esac
      sign-file sha512 %{keydir}/key.pem %{keydir}/cert.der "${ko}"
      case "${mod}" in
        *.ko.zst) zstd -q -19 --rm "${ko}" ;;
        *.ko.xz) xz --check=crc32 --lzma2=dict=1MiB "${ko}" ;;
      esac
      count=$((count + 1))
    done < <(find "%{install-root}%{indep-libdir}/modules" -type f \( -name '*.ko' -o -name '*.ko.zst' -o -name '*.ko.xz' \) -print0)
    echo "signed ${count} modules"
    [ "${count}" -gt 0 ]

    # Keep the public certificate; destroy the key.
    install -Dm644 %{keydir}/cert.pem "%{install-root}%{datadir}/rouge/linux-module-cert.crt"
    rm -rf %{keydir}
    test ! -e %{keydir}
