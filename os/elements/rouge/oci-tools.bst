# Build-time helpers for the OCI image step, and how the image is cut into
# layers (spec 29). Not part of the image.
# License texts: none. Tools used while the image is made, in no image.
kind: manual

sources:
- kind: local
  path: files/oci

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# fc-cache, for the image step's font caches (include/oci-image.yml, T373).
runtime-depends:
- freedesktop-sdk.bst:components/fontconfig.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm755 normalize-layers.py "%{install-root}%{libexecdir}/rouge/normalize-layers"
  # Dates that follow from content: font folders, GStreamer plugins.
  - install -Dm755 content-dates.py "%{install-root}%{libexecdir}/rouge/content-dates"
  # Which firmware the kernel can use, and the image's check of it
  # (rouge/firmware.bst, include/oci-image.yml).
  - install -Dm755 firmware.py "%{install-root}%{libexecdir}/rouge/firmware"
  # Identical compiled locales stored once (include/oci-image.yml).
  - install -Dm755 link-identical.py "%{install-root}%{libexecdir}/rouge/link-identical"
  # How the image is cut into layers (spec 29).
  - install -Dm644 -t "%{install-root}%{datadir}/rouge/layers" layers/config.json
