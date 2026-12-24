# NetworkManager's settings, and where it keeps saved networks: the machine
# area, shared by everyone who uses the computer (D35, task T897). See
# files/network/. A cable needs no saved network: NetworkManager makes a
# profile in memory for each wired card, with an address from DHCP.
kind: manual

sources:
- kind: local
  path: files/network

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:components/networkmanager.bst
- rouge/machine-area.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 10-rouge.conf "%{install-root}%{indep-libdir}/NetworkManager/conf.d/10-rouge.conf"
  - install -Dm644 50-rouge-network.conf "%{install-root}%{indep-libdir}/systemd/system/NetworkManager.service.d/50-rouge-network.conf"
  - install -Dm644 50-rouge-clock.conf "%{install-root}%{indep-libdir}/systemd/timesyncd.conf.d/50-rouge-clock.conf"
  - install -Dm755 50-rouge-clock "%{install-root}%{indep-libdir}/NetworkManager/dispatcher.d/50-rouge-clock"

# The translations of NetworkManager's own programs (11 MB) are left out: no
# screen of ours shows their words. Done when the image is composed, as they
# are another element's files.
public:
  bst:
    integration-commands:
    - find "%{datadir}/locale" -name NetworkManager.mo -delete
