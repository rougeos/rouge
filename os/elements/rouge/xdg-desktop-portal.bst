# The portal frontend (xdg-desktop-portal), with our Flatpak
# (rouge/flatpak.bst) instead of freedesktop-sdk's.
#
# freedesktop-sdk's components/xdg-desktop-portal.bst is a filter of the
# same built element whose run-time dependencies include its own
# components/flatpak.bst: listing it would put both Flatpaks in the image,
# and their files overlap. This filter is a copy of it (freedesktop-sdk tag
# freedesktop-sdk-26.08.6, MIT License, Copyright the Freedesktop-SDK
# Developers) with only that one dependency changed. The portal itself is
# freedesktop-sdk's artifact, unchanged, from its public cache.
kind: filter

build-depends:
- freedesktop-sdk.bst:components/_private/xdg-desktop-portal-base.bst

runtime-depends:
- rouge/flatpak.bst
- freedesktop-sdk.bst:components/fontconfig.bst
- freedesktop-sdk.bst:components/fuse3.bst
- freedesktop-sdk.bst:components/geoclue-libs.bst
- freedesktop-sdk.bst:components/glib.bst
- freedesktop-sdk.bst:components/libgudev.bst
- freedesktop-sdk.bst:components/pipewire-daemon.bst
- freedesktop-sdk.bst:components/xdg-desktop-portal-manifest.bst
- freedesktop-sdk.bst:components/xdg-portal-interfaces.bst

config:
  include-orphans: True
  exclude:
  - interfaces

# Its licence files, which another filter of the same element also carries
# (freedesktop-sdk's own list; the path is spelled out because
# project_licensedir would name our project here, not freedesktop-sdk).
public:
  bst:
    overlap-whitelist:
    - "%{licensedir}/freedesktop-sdk/xdg-desktop-portal"
    - "%{licensedir}/freedesktop-sdk/xdg-desktop-portal/**"
