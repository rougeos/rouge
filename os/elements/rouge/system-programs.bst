# Outside a sandbox only the system's programs run (D413, task T276;
# os/docs/system-programs.md): a BPF security module, the program that loads
# it and writes its lines, and their two units. Its source is ours
# (os/system-programs). Every image carries it in the state "log".
#
# vmlinux.h is made here from the BTF of the image's own kernel, never a
# file of the repository; the program relocates at load (CO-RE).
kind: manual

sources:
- kind: local
  path: system-programs

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/llvm.bst
# bpftool (freedesktop-sdk calls the element private; it is what its
# systemd builds its own BPF programs with).
- freedesktop-sdk.bst:components/_private/bpf.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/libbpf.bst

# The kernel whose types the program is built against: the image's own, the
# same choice as rouge/system.bst's.
(?):
- kernel == "fdsdk" and variant not in ["pages16k", "apple"]:
    build-depends:
      (>):
      - freedesktop-sdk.bst:components/linux.bst
- kernel == "rouge" and variant not in ["pages16k", "apple"]:
    build-depends:
      (>):
      - kernel/relink-kit.bst
- variant == "pages16k":
    build-depends:
      (>):
      - variants/pages16k/relink-kit.bst
- variant == "apple":
    build-depends:
      (>):
      - variants/apple/relink-kit.bst

variables:
  optimize-debug: False
  unitdir: '%{indep-libdir}/systemd/system'
  program: '%{libexecdir}/rouge-system-programs/rouge-system-programs'
  (?):
  - arch == "aarch64":
      bpf_arch: arm64
  - arch == "x86_64":
      bpf_arch: x86

config:
  build-commands:
  - |
    set -e
    n=$(find /usr/src /usr/lib/modules -name vmlinux -type f | wc -l)
    [ "${n}" = 1 ] || { echo "expected one vmlinux with the kernel's BTF, found ${n}" >&2; exit 1; }
    bpftool btf dump file "$(find /usr/src /usr/lib/modules -name vmlinux -type f)" format c >vmlinux.h
    clang -g -O2 -target bpf -mcpu=v3 -D__TARGET_ARCH_%{bpf_arch} -I. -c rule.bpf.c -o rule.bpf.o
    bpftool gen skeleton rule.bpf.o name rule_bpf >rule.skel.h
    gcc ${CFLAGS} -Wall -Werror -o rouge-system-programs main.c ${LDFLAGS} -lbpf
    gcc ${CFLAGS} -Wall -Werror -o test_line test_line.c ${LDFLAGS}
    ./test_line
  install-commands:
  - install -Dm755 rouge-system-programs "%{install-root}%{program}"
  - install -Dm644 -t "%{install-root}%{unitdir}" units/rouge-system-programs.service units/rouge-system-programs-journal.service
  - install -d "%{install-root}%{unitdir}/sysinit.target.wants"
  - ln -s ../rouge-system-programs.service "%{install-root}%{unitdir}/sysinit.target.wants/"
  # The journal's writer is not early (see its unit).
  - install -d "%{install-root}%{unitdir}/multi-user.target.wants"
  - ln -s ../rouge-system-programs-journal.service "%{install-root}%{unitdir}/multi-user.target.wants/"
  # GPL-3.0-only for the folder; rule.bpf.c is MIT OR GPL-2.0-only (NOTICE).
  - install -Dm644 -t "%{install-root}%{datadir}/licenses/rouge-system-programs" LICENSE LICENSE-MIT NOTICE COPYING
