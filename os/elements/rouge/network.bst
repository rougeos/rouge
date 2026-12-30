# NetworkManager's settings, who may speak to it, and where it keeps saved
# networks: the machine area, shared by everyone who uses the computer (D35,
# task T897). See files/network/. A cable needs no saved network:
# NetworkManager makes a profile in memory for each wired card, with an
# address from DHCP.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/network

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:components/networkmanager.bst
- freedesktop-sdk.bst:components/wpa-supplicant.bst
- rouge/machine-area.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 10-rouge.conf "%{install-root}%{indep-libdir}/NetworkManager/conf.d/10-rouge.conf"
  # Our file starts NetworkManager by the line of its own unit and one option
  # more. When that line is another one after an update, look at what has
  # changed, and then write the new one here.
  - |
    start=
    while IFS= read -r line; do
      case "${line}" in ExecStart=*) start="${start}${line#ExecStart=}" ;; esac
    done < "%{indep-libdir}/systemd/system/NetworkManager.service"
    case "${start}" in
      "/usr/bin/NetworkManager --no-daemon" | "/usr/sbin/NetworkManager --no-daemon") ;;
      *) echo "NetworkManager is started by another line now: ${start}" >&2; exit 1 ;;
    esac
    is_put=
    while IFS= read -r line; do
      case "${line}" in "ExecStart=@START@ "*) line="ExecStart=${start} ${line#ExecStart=@START@ }"; is_put=1 ;; esac
      printf '%s\n' "${line}"
    done < 50-rouge-network.conf > ready.conf
    [ -n "${is_put}" ]
  - install -Dm644 ready.conf "%{install-root}%{indep-libdir}/systemd/system/NetworkManager.service.d/50-rouge-network.conf"
  - install -Dm644 50-rouge-clock.conf "%{install-root}%{indep-libdir}/systemd/timesyncd.conf.d/50-rouge-clock.conf"
  - install -Dm755 50-rouge-clock "%{install-root}%{indep-libdir}/NetworkManager/dispatcher.d/50-rouge-clock"
  # The Wi-Fi helper under its own user (T2201).
  - install -Dm644 50-rouge-wifi.conf "%{install-root}%{indep-libdir}/systemd/system/wpa_supplicant.service.d/50-rouge-wifi.conf"
  - install -Dm644 -t "%{install-root}%{indep-libdir}/sysusers.d" sysusers/rouge-wifi.conf
  # Only the system changes the networks until the service is there (T898):
  # one rule of polkit's and one file of the bus's, for NetworkManager and
  # wpa_supplicant.
  - install -Dm644 -t "%{install-root}%{datadir}/polkit-1/rules.d" 60-rouge-network.rules
  - install -Dm644 -t "%{install-root}%{datadir}/dbus-1/system.d" rouge-network.conf
  # Its folder's size limit in the machine area (files/machine-area).
  - install -Dm644 network-area.conf "%{install-root}%{indep-libdir}/rouge/area.d/network.conf"

# The translations of NetworkManager's own programs (11 MB) are left out: no
# screen of ours shows their words. And the bus files that come with it and
# with wpa_supplicant: ours stands alone for the two names, so that nothing
# rests on the order of files, and the image is not made with another file
# that speaks of them. Done when the image is composed, as they are other
# elements' files. os/tools/image-absent checks it.
public:
  bst:
    integration-commands:
    - find "%{datadir}/locale" -name NetworkManager.mo -delete
    - |
      cd "%{datadir}/dbus-1/system.d"
      rm org.freedesktop.NetworkManager.conf wpa_supplicant.conf
      others="$(grep -rlE '"(org\.freedesktop\.NetworkManager|fi\.w1\.wpa_supplicant1)"' . %{sysconfdir}/dbus-1 | grep -vx './rouge-network.conf' || true)"
      if [ -n "${others}" ]; then echo "another bus file for the network: ${others}" >&2; exit 1; fi
