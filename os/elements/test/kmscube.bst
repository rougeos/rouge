# TEST IMAGE ONLY (task T069): kmscube, which draws a spinning cube
# straight to the screen through DRM/KMS, GBM and EGL with OpenGL ES, with
# no compositor: it tells a driver problem from a compositor problem.
# Mesa's own test program (MIT License); it has no releases, so a commit
# of its main branch is pinned (2025-10-24, the latest on 2026-12-16).
kind: manual

sources:
- kind: git_repo
  url: freedesktop:mesa/kmscube.git
  track: master
  ref: f60e50e887d3c49e91ac9b06d8199b36152632fa

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-meson.bst
# EGL and OpenGL ES headers and pkg-config files (glvnd's libraries).
- freedesktop-sdk.bst:components/mesa-headers.bst
- freedesktop-sdk.bst:components/dummy-gbm.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/libdrm.bst
- freedesktop-sdk.bst:components/libglvnd.bst

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  testdir: '%{libexecdir}/rouge-test/graphics'

config:
  build-commands:
  - meson setup _build --prefix="%{prefix}" --buildtype=release -Dgstreamer=disabled
  - ninja -C _build -j "${MAXJOBS}"
  install-commands:
  - install -Dm755 _build/kmscube "%{install-root}%{testdir}/kmscube"
  - install -Dm644 COPYING "%{install-root}%{datadir}/licenses/kmscube/COPYING"
