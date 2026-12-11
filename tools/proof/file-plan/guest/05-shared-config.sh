#!/usr/bin/env bash
# Guest, step 5: NetworkManager, BlueZ and the hostname keeping their state in the
# machine area (mounted at /var/lib/rouge/area by 04-machine-area.sh).
#   05-shared-config.sh setup    bind-mount units ordered before the daemons
#   05-shared-config.sh exercise save a Wi-Fi profile, set the hostname, start bluetoothd
#   05-shared-config.sh verify   after reboot: did it all come back from the area?
#   05-shared-config.sh wifi     mac80211_hwsim + hostapd: online before anyone signs in?
set -uo pipefail
OUT=/opt/proof/results; mkdir -p "$OUT"; exec > >(tee -a "$OUT/05-shared-config.log") 2>&1
S=/var/lib/rouge/area/shared
x() { echo "+ $*"; "$@"; echo "[rc=$?]"; }
unit() {  # $1 what $2 where $3 Before=
  local name; name=$(systemd-escape -p --suffix=mount "$2")
  cat > /etc/systemd/system/$name <<EOF
[Unit]
Description=Shared config: $2
RequiresMountsFor=/var/lib/rouge/area
Before=$3
[Mount]
What=$1
Where=$2
Type=none
Options=bind
[Install]
RequiredBy=$3
EOF
  echo $name
}
case "$1" in
setup)
  mkdir -p /var/lib/bluetooth
  [ -s $S/hostname ] || hostname > $S/hostname
  # A file bind mount for /etc/hostname, exactly as spec 04 section 3.3 proposes.
  u1=$(unit $S/networkmanager /etc/NetworkManager/system-connections NetworkManager.service)
  u2=$(unit $S/bluetooth /var/lib/bluetooth bluetooth.service)
  u3=$(unit $S/hostname /etc/hostname "systemd-hostnamed.service")
  systemctl daemon-reload; systemctl enable $u1 $u2 $u3
  systemctl stop NetworkManager bluetooth systemd-hostnamed 2>/dev/null
  x systemctl start $u1 $u2 $u3
  systemctl start NetworkManager bluetooth
  findmnt -o TARGET,SOURCE | grep -E 'system-connections|bluetooth|hostname'
  ;;
hostname-symlink)
  # Second attempt: /etc/hostname as a symlink into the area. hostnamed's atomic
  # write replaces the symlink with a regular file, so the area is not updated.
  systemctl disable --now etc-hostname.mount
  rm -f /etc/hostname; ln -s $S/hostname /etc/hostname
  x hostnamectl set-hostname proof-machine
  ls -la /etc/hostname; echo "area copy: $(cat $S/hostname)"
  ;;
hostname-sync)
  # Third attempt: /etc/hostname is an ordinary file (in RAM on the real OS);
  # copied from the area before hostnamed starts, copied back when it changes.
  cat > /etc/systemd/system/rouge-hostname-load.service <<EOF
[Unit]
Description=Load the hostname from shared config
DefaultDependencies=no
RequiresMountsFor=/var/lib/rouge/area
Before=systemd-hostnamed.service NetworkManager.service sysinit.target
[Service]
Type=oneshot
ExecStart=/bin/sh -c 'install -m 644 $S/hostname /etc/hostname && hostname -F /etc/hostname'
[Install]
WantedBy=sysinit.target
EOF
  cat > /etc/systemd/system/rouge-hostname-save.path <<'EOF'
[Path]
PathChanged=/etc/hostname
[Install]
WantedBy=multi-user.target
EOF
  cat > /etc/systemd/system/rouge-hostname-save.service <<EOF
[Service]
Type=oneshot
ExecStart=/bin/sh -c 'install -m 644 /etc/hostname $S/hostname.tmp && mv $S/hostname.tmp $S/hostname'
EOF
  systemctl daemon-reload; systemctl enable --now rouge-hostname-load.service rouge-hostname-save.path
  x hostnamectl set-hostname proof-machine-2; sleep 2
  echo "/etc/hostname: $(cat /etc/hostname)  area copy: $(cat $S/hostname)"
  ;;
exercise)
  echo "== save a WPA2 Wi-Fi network (system-owned secret)"
  x nmcli connection add type wifi con-name ProofNet ifname '*' ssid ProofNet wifi-sec.key-mgmt wpa-psk wifi-sec.psk proof-psk-123 \
     connection.autoconnect yes
  ls -la $S/networkmanager; grep -E 'ssid|psk' $S/networkmanager/*
  echo "== set the hostname through hostnamed (writes /etc/hostname)"
  x hostnamectl set-hostname proof-machine
  cat /etc/hostname $S/hostname; hostnamectl --static
  journalctl -u systemd-hostnamed -n 5 --no-pager
  echo "== bluetoothd state directory"
  systemctl status bluetooth --no-pager | head -5; ls -la $S/bluetooth
  ;;
verify)
  echo "== $(date -u +%T) after reboot, nobody signed in ($(loginctl list-sessions --no-legend | wc -l) sessions)"
  findmnt -o TARGET,SOURCE | grep -E 'rouge|system-connections|bluetooth|hostname'
  echo "hostname: $(hostname) static: $(hostnamectl --static)"
  nmcli -f NAME,TYPE,FILENAME connection show
  nmcli -f DEVICE,TYPE,STATE,CONNECTION device
  systemctl is-active NetworkManager bluetooth
  ;;
wifi)
  # Test fixture (not part of the design): two simulated radios; wlan1 is an access
  # point "ProofNet" run by hostapd, wlan0 is the machine's Wi-Fi under NetworkManager.
  echo "== virtual Wi-Fi (mac80211_hwsim) + hostapd"
  dnf -y -q install "kernel-modules-internal-$(uname -r)" hostapd iw >/dev/null 2>&1
  echo mac80211_hwsim > /etc/modules-load.d/proof-hwsim.conf
  echo "options mac80211_hwsim radios=2" > /etc/modprobe.d/proof-hwsim.conf
  cat > /etc/NetworkManager/conf.d/90-proof-unmanage-ap.conf <<'EOF'
[keyfile]
unmanaged-devices=interface-name:wlan1
EOF
  cat > /etc/proof-hostapd.conf <<'EOF'
interface=wlan1
driver=nl80211
ssid=ProofNet
hw_mode=g
channel=6
wpa=2
wpa_key_mgmt=WPA-PSK
rsn_pairwise=CCMP
wpa_passphrase=proof-psk-123
EOF
  cat > /etc/systemd/system/proof-ap.service <<'EOF'
[Unit]
Description=Test fixture: simulated access point
After=systemd-modules-load.service sys-subsystem-net-devices-wlan1.device
Wants=sys-subsystem-net-devices-wlan1.device
After=NetworkManager.service
[Service]
ExecStart=/usr/sbin/hostapd /etc/proof-hostapd.conf
ExecStartPost=-/usr/sbin/ip addr add 192.168.77.1/24 dev wlan1
[Install]
WantedBy=multi-user.target
EOF
  modprobe mac80211_hwsim radios=2
  systemctl daemon-reload; systemctl enable --now proof-ap.service; systemctl restart NetworkManager
  sleep 15
  nmcli -f DEVICE,TYPE,STATE,CONNECTION device
  ip -4 addr show wlan0 | grep inet || echo "wlan0 has no IPv4 (no DHCP server on the simulated AP; association is what counts)"
  iw dev wlan0 link
  ;;
esac
