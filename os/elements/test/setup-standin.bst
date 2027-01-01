# TEST IMAGE ONLY (tasks T1757, T2944): a stand-in for the first start's setup
# program, for the tests that steer it (os/docs/setup.md). It is at a path of
# its own, and a test has the setup's unit start it with a drop-in. Until the
# real program (apps/onboarding.bst) is started at the program's path, it is
# at that path too, so that a new computer's setup starts.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/test-setup-standin

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/python3.bst
- services/setup/setup.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm755 program "%{install-root}%{libexecdir}/rouge-test/setup-standin"
  # Goes when apps/onboarding.bst installs its script there: the real program's path.
  - install -Dm755 program "%{install-root}%{libexecdir}/rouge-setup/program"
  - install -Dm644 50-rouge-test-standin.conf "%{install-root}%{indep-libdir}/systemd/system/rouge-setup-first.service.d/50-rouge-test-standin.conf"
