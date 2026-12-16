# Our systemd preset files (spec 08 section 2.2). The image is composed
# with `systemctl preset-all` (freedesktop-sdk's prepare-image.sh, run by
# include/oci-image.yml), and freedesktop-sdk ships no catch-all preset, so
# every unit with an [Install] section is enabled unless a preset file says
# otherwise. Ours sorts first, so its lines win over every other file.
kind: manual

sources:
- kind: local
  path: files/presets

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system-preset" 10-rouge.preset
