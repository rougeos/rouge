# What the computer itself remembers (task T863, stage 1): its language,
# keyboard, time zone and name, kept by systemd's own services in a folder of
# the machine area. Drop-ins tell each service where; a small program checks
# the files once the area is open and applies the time zone and the name.
# And a polkit rule: who may change them (T2960).
# See os/docs/computer-answers.md and files/computer/rouge-computer.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/computer

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# python3 and systemd come with rouge/system.bst, which lists this element.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- rouge/machine-area.bst

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'

config:
  install-commands:
  - install -Dm755 rouge-computer "%{install-root}%{libexecdir}/rouge/computer"
  - install -Dm644 -t "%{install-root}%{datadir}/polkit-1/rules.d" 60-rouge-computer.rules
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-computer.service rouge-computer.path rouge-computer-changed.service
  - |
    for s in localed timedated hostnamed; do
      install -Dm644 "50-rouge-computer-$s.conf" "%{install-root}%{unitdir}/systemd-$s.service.d/50-rouge-computer.conf"
    done
