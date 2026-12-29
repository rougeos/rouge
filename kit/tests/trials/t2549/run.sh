# T2549, a trial and not to land: LibreOffice from Flathub under our compositor, on the runner itself.
set -eu
cd "$GITHUB_WORKSPACE"
sudo add-apt-repository -y ppa:flatpak/stable >/dev/null
sudo apt-get update -qq
sudo apt-get install -y -qq flatpak dbus-user-session pkg-config libwayland-dev libxkbcommon-dev libegl-dev libgles-dev libgbm-dev libdrm-dev libseat-dev libinput-dev libudev-dev libpixman-1-dev libsystemd-dev libdisplay-info-dev >/dev/null
sudo sysctl -q -w kernel.apparmor_restrict_unprivileged_userns=0 || true
flatpak --version
(cd desktop/compositor && cargo build --locked --profile checked --features test-hooks --bins --examples 2>&1 | grep -E "^error|^warning: unused|Finished" ; exit "${PIPESTATUS[0]}")
(cd kit/system/helper && cargo build --locked 2>&1 | grep -E "^error|Finished"; exit "${PIPESTATUS[0]}")
helper=$(find "$PWD/kit" -type f -name kit-system -perm -u+x | head -1)
sudo loginctl enable-linger "$USER"
export XDG_RUNTIME_DIR=/run/user/$(id -u)
for i in $(seq 100); do [ -S "$XDG_RUNTIME_DIR/bus" ] && break; sleep 0.1; done
export DBUS_SESSION_BUS_ADDRESS=unix:path=$XDG_RUNTIME_DIR/bus
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak install --user -y --noninteractive flathub org.libreoffice.LibreOffice >/dev/null
flatpak info --user org.libreoffice.LibreOffice | grep -E "Version|Arch"
python3 kit/tests/trials/t2549/trial.py "$PWD/desktop/compositor/target/checked" "$helper"
node --experimental-strip-types kit/tests/trials/t2549/replay.mjs "$KIT_JOB_FILES/snapshots.json"
