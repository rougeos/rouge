# The sound settings of ours, in every image (files/sound): what a program gets
# from the sound server is what it needs to play and to record (T1740), a
# PC's beeper is not a sound output (T1828), and WirePlumber asks the priority
# service itself, as the sound server does (T1810). The servers read no
# settings file of the person's (T2157). And what the portal's front end set
# for a connection that it made for an app stands (T2057): a setting and its
# script, checked here to be packed together.
# Integrity tests G3, G24 and G32. Listed by rouge/system.bst.
# License texts: none. Only our own files (MIT): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/sound

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{datadir}/pipewire/pipewire-pulse.conf.d" 50-rouge-sound.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/modprobe.d" 60-rouge-no-beeper.conf
  - install -Dm644 -t "%{install-root}%{datadir}/pipewire" rouge-wireplumber.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/user/wireplumber.service.d" 50-rouge-priority.conf
  - |
    for u in pipewire pipewire-pulse filter-chain wireplumber; do
      install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/user/${u}.service.d" 50-rouge-image-settings.conf
    done
  - install -Dm644 -t "%{install-root}%{datadir}/wireplumber/wireplumber.conf.d" 50-rouge-portal.conf
  - install -Dm644 -t "%{install-root}%{datadir}/wireplumber/scripts/client" rouge-portal-connections.lua
  # Neither without the other: the setting names the script as WirePlumber looks for it, and requires it.
  - |
    cd "%{install-root}%{datadir}/wireplumber"
    [ -s scripts/client/rouge-portal-connections.lua ]
    case "$(cat wireplumber.conf.d/50-rouge-portal.conf)" in
    *"name = client/rouge-portal-connections.lua, type = script/lua"*"script.client.rouge-portal-connections = required"*) ;;
    *) echo "50-rouge-portal.conf does not name rouge-portal-connections.lua, or does not require it"; exit 1 ;;
    esac
