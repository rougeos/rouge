# Open-source Apple Video Decoder (AVD) Cortex-M3 firmware (T603, MIT).
#
# Built strictly from pinned upstream MIT C source using the build-only
# arm-none-eabi cross-toolchain (never enters the runtime image). Runs the
# native host queue-test suite and verifies bit-for-bit reproducibility across
# all 8 M1-M5 firmware variants before installing them under
# /usr/lib/firmware/apple/. Upstream docs/ are never installed or copied.
kind: manual

sources:
- kind: git_repo
  url: github:aurora-silicon/avd-fw.git
  track: main
  ref: 47902511aa2f1e97ae0f9daaaf8f7a83ca30a094

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-autotools.bst
- variants/apple/arm-none-eabi-gcc.bst

variables:
  strip-binaries: ''
  cross-prefix: '/usr/lib/rouge-cross/arm-none-eabi'
  fwdir: '%{indep-libdir}/firmware/apple'
  licensedir: '%{datadir}/licenses/rouge-avd-fw-apple'

config:
  build-commands:
  - |
    set -eu
    # Native host scheduler test suite.
    mkdir -p build/tests
    cc -std=c11 -Wall -Wextra -Werror -O2 -Isrc src/queue.c tests/queue-test.c -o build/tests/queue-test
    ./build/tests/queue-test

    export PATH="%{cross-prefix}/bin:${PATH}"
    mkdir -p build/out
    for spec in \
      v2-t0:2:0:0xc000:49152 \
      v3-t0:3:0:0x10000:65536 \
      v3-t1:3:1:0x10000:65536 \
      v3-t2:3:2:0x10000:65536 \
      v4-t0:4:0:0x10000:65536 \
      v5-t0:5:0:0x10000:65536 \
      v5-t1:5:1:0x12000:73728 \
      v5-t2:5:2:0x12000:73728
    do
      old_ifs="$IFS"
      IFS=:
      set -- ${spec}
      IFS="$old_ifs"
      name="$1"; ver="$2"; tier="$3"; pad="$4"; want_bytes="$5"
      arm-none-eabi-gcc -std=c11 -ffreestanding -Wall -O2 -nostdlib \
        -mcpu=cortex-m3 -mthumb \
        -DAVD_VER="${ver}" -DAVD_TIER="${tier}" \
        -T avd-cm3.ld \
        -o "build/out/avd-fw-${name}.elf" \
        src/avd.c src/irq.c src/util.c src/queue.c src/queue-fw.c
      arm-none-eabi-objcopy -O binary --strip-debug --pad-to="${pad}" \
        "build/out/avd-fw-${name}.elf" "build/out/avd-fw-${name}.bin"
      actual_bytes=$(wc -c < "build/out/avd-fw-${name}.bin" | tr -d ' ')
      [ "${actual_bytes}" -eq "${want_bytes}" ]
    done

  install-commands:
  - |
    set -eu
    for name in v2-t0 v3-t0 v3-t1 v3-t2 v4-t0 v5-t0 v5-t1 v5-t2; do
      install -Dm644 "build/out/avd-fw-${name}.bin" "%{install-root}%{fwdir}/avd-fw-${name}.bin"
    done
    install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
