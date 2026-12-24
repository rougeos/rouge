# The portal frontend (xdg-desktop-portal), with our Flatpak
# (rouge/flatpak.bst) instead of freedesktop-sdk's.
#
# freedesktop-sdk's components/xdg-desktop-portal.bst is a filter of the
# same built element whose run-time dependencies include its own
# components/flatpak.bst: listing it would put both Flatpaks in the image,
# and their files overlap. The run-time dependencies here are a copy of its
# (freedesktop-sdk tag freedesktop-sdk-26.08.6, MIT License, Copyright the
# Freedesktop-SDK Developers) with only that one changed. The portal itself is
# freedesktop-sdk's artifact, from its public cache
# (rouge/xdg-desktop-portal-files.bst), unchanged but for one line.
#
# That line is Requisite=graphical-session.target in its user unit (T341).
# With it, a question asked while the session is not up (before it, or while
# the compositor starts again) fails the unit's job, of which the bus does
# not hear: it holds the name, and every app that asks, for 120 s. Without
# it the front end starts and answers (os/docs/service.md, "The portal's
# front end"). A drop-in cannot take a Requisite= away. The build fails if
# the line is not there exactly once, so that a new version is read again.
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- filename: rouge/xdg-desktop-portal-files.bst
  config:
    location: /portal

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

variables:
  # Stripped already, with its debugging information beside it.
  strip-binaries: ''
  unit: '%{indep-libdir}/systemd/user/xdg-desktop-portal.service'

config:
  install-commands:
  - cp -a /portal/. "%{install-root}/"
  # The shell alone: this sandbox has no grep and no sed.
  - |
    set -eu
    n=0; other=0
    while IFS= read -r l || [ -n "$l" ]; do
      case "$l" in
        Requisite=graphical-session.target) n=$((n + 1)) ;;
        Requisite*) other=$((other + 1)) ;;
        *) printf '%s\n' "$l" ;;
      esac
    done < "/portal%{unit}" > unit
    [ "$n" = 1 ] && [ "$other" = 0 ] || {
      echo "xdg-desktop-portal.service: Requisite=graphical-session.target is there $n times (one expected), another Requisite= $other times (none expected)"
      exit 1
    }
    install -m644 unit "%{install-root}%{unit}"

# Its licence files, which another filter of the same element also carries
# (freedesktop-sdk's own list; the path is spelled out because
# project_licensedir would name our project here, not freedesktop-sdk).
public:
  bst:
    overlap-whitelist:
    - "%{licensedir}/freedesktop-sdk/xdg-desktop-portal"
    - "%{licensedir}/freedesktop-sdk/xdg-desktop-portal/**"
