# Build tool, never in an image (task T257, stage 2): esbuild, the bundler
# that makes each app's one-file bundle in the build sandbox, built from its
# Go source at the tag of the version kit's lock file names (esbuild 0.28.2),
# not taken from the npm registry, where it is a prebuilt binary per
# platform (D179). Its npm package's JavaScript is taken separately as text
# and pointed at this binary through ESBUILD_BINARY_PATH.
#
# Its one Go dependency, golang.org/x/sys, is a go_module source pinned from
# esbuild's go.sum.
kind: manual

sources:
- kind: git_repo
  url: github:evanw/esbuild.git
  track: v0.28.2
  ref: v0.28.2-0-g609683d892977362a0f99026cb74b96263d728a9
- kind: go_module
  url: golang:sys.git
  module: golang.org/x/sys
  ref:
    go-version: v0.0.0-20220715151400-c0bba94af5f8
    git-ref: c0bba94af5f85fbad9f6dc2e04ed5b8fac9696cf

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/go.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  kitbuilddir: '%{libdir}/rouge-kit-build'
  licensedir: '%{datadir}/licenses/rouge-kit-build/esbuild'

environment:
  CGO_ENABLED: '0'
  GOFLAGS: -mod=vendor -trimpath
  GOTOOLCHAIN: local
  GOPROXY: 'off'
  GOCACHE: '%{build-root}/.go-cache'
  GOPATH: '%{build-root}/.go-path'

config:
  build-commands:
  - go version
  - go build -ldflags=-s\ -w -o esbuild ./cmd/esbuild
  - ./esbuild --version

  install-commands:
  - install -Dm755 esbuild "%{install-root}%{kitbuilddir}/bin/esbuild"
  - install -Dm644 LICENSE.md "%{install-root}%{licensedir}/LICENSE.md"
  - install -Dm644 vendor/golang.org/x/sys/LICENSE "%{install-root}%{licensedir}/golang.org-x-sys/LICENSE"
  - |
    if [ -e vendor/golang.org/x/sys/PATENTS ]; then
      install -Dm644 vendor/golang.org/x/sys/PATENTS "%{install-root}%{licensedir}/golang.org-x-sys/PATENTS"
    fi
