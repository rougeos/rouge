# The boot loader, systemd-boot, with one patch of ours (tasks T2351, T2493):
# its entry for a Windows always starts it by way of the firmware, so that
# Windows finds the same start every time, and it lists a Windows on another
# disk too (os/patches/systemd, with its NOTICE, D423; the row in
# os/docs/upstream.md; os/docs/install.md).
#
# It takes the place of freedesktop-sdk's, file for file, in every image, also
# where there is no Windows: one loader is signed (os/tools/seal-image) and
# tested. So this element depends on theirs, to be staged after it, and may
# write over that one file. Nothing else of systemd is ours.
#
# The version is systemd's and a number of ours: 261.5-2. That is newer than
# 261.5 and older than 261.6 for bootctl and for os/files/stop/shared-efi,
# which replace a loader by its version alone. Raise the number with each
# change of the patch or of an option here, or computers keep the one before.
#
# Adapted from freedesktop-sdk elements/components/_private/systemd-base.bst at
# tag freedesktop-sdk-26.08.6 (MIT License, Copyright the Freedesktop-SDK
# Developers): the same source, of which the loader alone is built. At each
# freedesktop-sdk update, take its new pin and carry the patch over: the build
# stops while the two versions differ.
#
# The compiler's flags are freedesktop-sdk's too (its include/runtime.yml, -O2
# among them). Compared on 2026-12-28 for x86_64 and aarch64: without the patch
# and with their name and version, these options give their loader's program
# code; for aarch64 every section is the same, and only the time in the header
# differs. So what is meant to differ is the patch, the version, and our name
# in the list that Secure Boot revokes by (SBAT).
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:public-stacks/buildsystem-meson.bst
- freedesktop-sdk.bst:bootstrap/gawk.bst
- freedesktop-sdk.bst:bootstrap/grep.bst
- freedesktop-sdk.bst:bootstrap/sed.bst
- freedesktop-sdk.bst:components/gperf.bst
- freedesktop-sdk.bst:components/libcap.bst
- freedesktop-sdk.bst:components/patch.bst
- freedesktop-sdk.bst:components/python3-jinja2.bst
- freedesktop-sdk.bst:components/python3-pyelftools.bst
- freedesktop-sdk.bst:components/util-linux-libs.bst

depends:
- freedesktop-sdk.bst:components/systemd.bst

sources:
# freedesktop-sdk's own pin (its elements/include/systemd.yml).
- kind: git_repo
  url: github:systemd/systemd.git
  track: v261.*
  ref: v261.5-0-g2b06553d1d3930be79d68a47998a48a1fb088387
- kind: local
  path: patches/systemd
  directory: .rouge-patches

environment:
  JOBS: '%{max-jobs}'

environment-nocache:
- JOBS

variables:
  theirs: '261.5'
  ours: '%{theirs}-2'
  build-dir: _builddir
  loader-dir: '%{indep-libdir}/systemd/boot/efi'
  (?):
  - arch == 'x86_64':
      loader: 'systemd-bootx64.efi'
  - arch == 'aarch64':
      loader: 'systemd-bootaa64.efi'

config:
  configure-commands:
  - |
    says=$(LC_ALL=C grep -a -o '#### LoaderInfo: [^#]* ####' "%{loader-dir}/%{loader}" | head -n 1)
    [ "$says" = "#### LoaderInfo: systemd-boot %{theirs} ####" ] || {
      echo "freedesktop-sdk's loader says '$says', this element is for %{theirs}: take its pin and carry the patch over" >&2
      exit 1
    }
  - |
    for p in .rouge-patches/*.patch; do
      patch -p1 --fuzz=0 --no-backup-if-mismatch -i "$p"
    done
    rm -r .rouge-patches
  # Only what the loader needs: everything else of systemd stays off.
  - |
    meson setup . %{build-dir} --buildtype=plain --auto-features=disabled -Db_lto=true \
      --prefix=%{prefix} --libdir=%{libdir} --sysconfdir=%{sysconfdir} --localstatedir=%{localstatedir} \
      -Dmode=release -Dbootloader=enabled -Defi=true -Dtpm=true -Dtests=false -Dman=disabled \
      -Dsbat-distro=rouge -Dsbat-distro-generation=1 -Dsbat-distro-summary=Rouge \
      -Dsbat-distro-url=https://github.com/rougeos/rouge -Dversion-tag=%{ours}
  build-commands:
  - ninja -v -j ${JOBS} -C %{build-dir} src/boot/%{loader}
  # What was built says our version, by which a computer replaces its loader.
  - |
    LC_ALL=C grep -a -q '#### LoaderInfo: systemd-boot %{ours} ####' "%{build-dir}/src/boot/%{loader}"
  install-commands:
  - install -Dm644 "%{build-dir}/src/boot/%{loader}" "%{install-root}%{loader-dir}/%{loader}"
  - |
    %{install-licenses}

public:
  bst:
    overlap-whitelist:
    - '%{loader-dir}/%{loader}'
