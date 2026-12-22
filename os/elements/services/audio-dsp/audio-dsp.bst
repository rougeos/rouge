# rouge-audio-dsp: hardware-agnostic speaker protection lease and continuous-safe
# ceiling service (T316, T324 stage C1a; os/docs/service.md).
#
# Zero external crate dependencies (pure Rust std), so no cargo-vendor source
# is required. No maker profiles are embedded or installed by this element;
# hardware variants provide their own profiles under
# /usr/share/rouge/variants/<variant>/audio-dsp/.
#
# Cargo's [profile.release] strips the binary itself (strip = true), so
# BuildStream's debug-split step is disabled (strip-binaries: '') and the
# install guard verifies the shipped binary is a stripped ELF64 with no
# .symtab/.debug_* sections and no test/mock code compiled in.
#
# Kept in oci/test/stack.bst only (os/files/product-absent keeps it out of
# every product image until reviewed and binary size is weighed).
kind: manual

sources:
- kind: local
  path: services/audio-dsp
  directory: services/audio-dsp

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/grep.bst
- freedesktop-sdk.bst:components/python3.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  MAXJOBS: '%{max-jobs}'
  RUSTFLAGS: '-D warnings'

environment-nocache:
- MAXJOBS

variables:
  strip-binaries: ''
  name: rouge-audio-dsp
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - |
    set -eu
    cat <<'EOF' > abi_check.c
    #define _GNU_SOURCE
    #include <errno.h>
    #include <fcntl.h>
    #include <poll.h>
    #include <signal.h>
    #include <stddef.h>
    #include <stdint.h>
    #include <stdio.h>
    #include <sound/asound.h>
    #include <sound/tlv.h>
    #include <sys/ioctl.h>
    #include <time.h>

    #define CHECK(expr) _Static_assert((expr), "ABI mismatch: " #expr)

    /* Struct sizes and key offsets (src/alsa.rs) */
    CHECK(sizeof(struct snd_ctl_card_info) == 376);
    CHECK(offsetof(struct snd_ctl_card_info, card) == 0);
    CHECK(offsetof(struct snd_ctl_card_info, id) == 8);

    CHECK(sizeof(struct snd_ctl_elem_id) == 64);
    CHECK(offsetof(struct snd_ctl_elem_id, numid) == 0);
    CHECK(offsetof(struct snd_ctl_elem_id, iface) == 4);
    CHECK(offsetof(struct snd_ctl_elem_id, device) == 8);
    CHECK(offsetof(struct snd_ctl_elem_id, subdevice) == 12);
    CHECK(offsetof(struct snd_ctl_elem_id, name) == 16);
    CHECK(offsetof(struct snd_ctl_elem_id, index) == 60);

    CHECK(sizeof(struct snd_ctl_event) == 72);
    CHECK(offsetof(struct snd_ctl_event, type) == 0);
    CHECK(offsetof(struct snd_ctl_event, data.elem.mask) == 4);
    CHECK(offsetof(struct snd_ctl_event, data.elem.id) == 8);

    CHECK(sizeof(struct snd_ctl_elem_list) == 80);
    CHECK(offsetof(struct snd_ctl_elem_list, offset) == 0);
    CHECK(offsetof(struct snd_ctl_elem_list, space) == 4);
    CHECK(offsetof(struct snd_ctl_elem_list, used) == 8);
    CHECK(offsetof(struct snd_ctl_elem_list, count) == 12);
    CHECK(offsetof(struct snd_ctl_elem_list, pids) == 16);
    CHECK(offsetof(struct snd_ctl_elem_list, reserved) == 24);

    CHECK(sizeof(struct snd_ctl_elem_info) == 272);
    CHECK(offsetof(struct snd_ctl_elem_info, id) == 0);
    CHECK(offsetof(struct snd_ctl_elem_info, type) == 64);
    CHECK(offsetof(struct snd_ctl_elem_info, access) == 68);
    CHECK(offsetof(struct snd_ctl_elem_info, count) == 72);
    CHECK(offsetof(struct snd_ctl_elem_info, owner) == 76);
    CHECK(offsetof(struct snd_ctl_elem_info, value.integer.min) == 80);
    CHECK(offsetof(struct snd_ctl_elem_info, value.integer.max) == 88);
    CHECK(offsetof(struct snd_ctl_elem_info, value.integer.step) == 96);
    CHECK(offsetof(struct snd_ctl_elem_info, value.integer64.min) == 80);
    CHECK(offsetof(struct snd_ctl_elem_info, value.integer64.max) == 88);
    CHECK(offsetof(struct snd_ctl_elem_info, value.integer64.step) == 96);
    CHECK(offsetof(struct snd_ctl_elem_info, reserved) == 208);

    CHECK(sizeof(struct snd_ctl_elem_value) == 1224);
    CHECK(offsetof(struct snd_ctl_elem_value, id) == 0);
    CHECK(offsetof(struct snd_ctl_elem_value, value.integer.value) == 72);
    CHECK(offsetof(struct snd_ctl_elem_value, value.integer64.value) == 72);
    CHECK(offsetof(struct snd_ctl_elem_value, reserved) == 1096);

    CHECK(sizeof(struct snd_ctl_tlv) == 8);
    CHECK(offsetof(struct snd_ctl_tlv, numid) == 0);
    CHECK(offsetof(struct snd_ctl_tlv, length) == 4);
    CHECK(offsetof(struct snd_ctl_tlv, tlv) == 8);

    /* ALSA ioctl numbers */
    CHECK((uint32_t)SNDRV_CTL_IOCTL_CARD_INFO == 0x81785501U);
    CHECK((uint32_t)SNDRV_CTL_IOCTL_ELEM_LIST == 0xC0505510U);
    CHECK((uint32_t)SNDRV_CTL_IOCTL_ELEM_INFO == 0xC1105511U);
    CHECK((uint32_t)SNDRV_CTL_IOCTL_ELEM_READ == 0xC4C85512U);
    CHECK((uint32_t)SNDRV_CTL_IOCTL_ELEM_WRITE == 0xC4C85513U);
    CHECK((uint32_t)SNDRV_CTL_IOCTL_ELEM_LOCK == 0x40405514U);
    CHECK((uint32_t)SNDRV_CTL_IOCTL_ELEM_UNLOCK == 0x40405515U);
    CHECK((uint32_t)SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS == 0xC0045516U);
    CHECK((uint32_t)SNDRV_CTL_IOCTL_TLV_READ == 0xC008551AU);

    /* ALSA element types, access, TLV, and event masks */
    CHECK(SNDRV_CTL_ELEM_TYPE_BOOLEAN == 1);
    CHECK(SNDRV_CTL_ELEM_TYPE_INTEGER == 2);
    CHECK(SNDRV_CTL_ELEM_TYPE_INTEGER64 == 6);
    CHECK(SNDRV_CTL_ELEM_ACCESS_TLV_READ == (1U << 4));
    CHECK(SNDRV_CTL_TLVT_CONTAINER == 0U);
    CHECK(SNDRV_CTL_TLVT_DB_SCALE == 1U);
    CHECK(SNDRV_CTL_TLVD_DB_SCALE_MASK == 0xffffU);
    CHECK(SNDRV_CTL_TLVD_DB_SCALE_MUTE == 0x10000U);
    CHECK(SNDRV_CTL_EVENT_ELEM == 0);
    CHECK(SNDRV_CTL_EVENT_MASK_VALUE == (1U << 0));
    CHECK(SNDRV_CTL_EVENT_MASK_INFO == (1U << 1));
    CHECK(SNDRV_CTL_EVENT_MASK_TLV == (1U << 3));
    CHECK((uint32_t)SNDRV_CTL_EVENT_MASK_REMOVE == 0xffffffffU);

    /* POSIX/Linux clocks, signals, errnos, poll, open flags, and structs (src/alsa_linux.rs) */
    CHECK(CLOCK_MONOTONIC == 1);
    CHECK(CLOCK_BOOTTIME == 7);
    CHECK(SIGINT == 2);
    CHECK(SIGTERM == 15);
    CHECK(EINTR == 4);
    CHECK(EAGAIN == 11);
    CHECK(EBUSY == 16);
    CHECK(ENODEV == 19);
    CHECK(EINVAL == 22);
    CHECK(EPIPE == 32);
    CHECK(ESTRPIPE == 86);
    CHECK(POLLIN == 0x0001);
    CHECK(POLLERR == 0x0008);
    CHECK(POLLHUP == 0x0010);
    CHECK(POLLNVAL == 0x0020);
    CHECK(O_NONBLOCK == 04000);
    CHECK(O_CLOEXEC == 02000000);
    #if defined(__x86_64__)
    CHECK(O_NOFOLLOW == 0400000);
    #elif defined(__aarch64__)
    CHECK(O_NOFOLLOW == 0100000);
    #else
    #error "unsupported architecture for rouge-audio-dsp ABI check"
    #endif

    CHECK(sizeof(struct pollfd) == 8);
    CHECK(offsetof(struct pollfd, fd) == 0);
    CHECK(offsetof(struct pollfd, events) == 4);
    CHECK(offsetof(struct pollfd, revents) == 6);

    CHECK(sizeof(struct timespec) == 16);
    CHECK(offsetof(struct timespec, tv_sec) == 0);
    CHECK(offsetof(struct timespec, tv_nsec) == 8);

    CHECK(sizeof(sigset_t) == 128);
    CHECK(sizeof(struct sigaction) == 152);
    CHECK(offsetof(struct sigaction, sa_handler) == 0);
    CHECK(offsetof(struct sigaction, sa_mask) == 8);
    CHECK(offsetof(struct sigaction, sa_flags) == 136);
    CHECK(offsetof(struct sigaction, sa_restorer) == 144);

    int main(void) {
      puts("audio-dsp C header ABI check passed");
      return 0;
    }
    EOF
    cc -O2 -Wall -Werror abi_check.c -o abi_check
    ./abi_check
    rm -f abi_check abi_check.c
  - cargo test --frozen --offline --manifest-path services/audio-dsp/Cargo.toml --all-targets --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path services/audio-dsp/Cargo.toml --all-targets --jobs "${MAXJOBS}"
  - cargo build --release --frozen --offline --manifest-path services/audio-dsp/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 services/audio-dsp/target/release/rouge-audio-dsp "%{install-root}%{libexecdir}/%{name}/rouge-audio-dsp"
  - install -Dm644 services/audio-dsp/units/rouge-audio-dsp.service "%{install-root}%{unitdir}/rouge-audio-dsp.service"
  - install -Dm644 services/audio-dsp/sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/rouge-audio-dsp.conf"
  - install -Dm644 services/audio-dsp/LICENSE "%{install-root}%{licensedir}/LICENSE"
  - |
    set -eu
    bin="%{install-root}%{libexecdir}/%{name}/rouge-audio-dsp"
    [ -f "$bin" ]
    [ ! -L "$bin" ]
    python3 -I - "$bin" <<'PY'
    import struct, sys
    data = open(sys.argv[1], "rb").read()
    assert data[:4] == b"\x7fELF" and data[4] == 2, "not ELF64"
    endian = "<" if data[5] == 1 else ">"
    e_shoff = struct.unpack_from(endian + "Q", data, 40)[0]
    e_shentsize, e_shnum, e_shstrndx = struct.unpack_from(endian + "HHH", data, 58)
    assert e_shnum > 0 and e_shstrndx < e_shnum, "invalid ELF section headers"
    shstr_off, shstr_sz = struct.unpack_from(endian + "QQ", data, e_shoff + e_shstrndx * e_shentsize + 24)
    shstr = data[shstr_off:shstr_off + shstr_sz]
    for i in range(e_shnum):
        sh_name, sh_type = struct.unpack_from(endian + "II", data, e_shoff + i * e_shentsize)
        name = shstr[sh_name:shstr.find(b"\0", sh_name)].decode("ascii", "replace")
        assert sh_type != 2, f"binary is not stripped: SHT_SYMTAB section {name!r} present"
        assert not name.startswith(".debug"), f"binary is not stripped: debug section {name!r} present"
    PY
    for forbidden in \
      'MockBackend' \
      '--mock'
    do
      rc=0
      grep -aFq -- "$forbidden" "$bin" || rc=$?
      if [ "$rc" -ne 1 ]; then
        echo "audio-dsp.bst: guard check failed for '$forbidden' (grep rc=$rc)" >&2
        exit 1
      fi
    done
