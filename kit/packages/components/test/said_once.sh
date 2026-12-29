# TEMPORARY (T2635): builds, fetches Orca and walks. From kit/: bash packages/components/test/said_once.sh "today quiet"
K=$(pwd); T=$(git rev-parse --show-toplevel); here=packages/components/test
variants=${1:-today}
[ "${KIT_BUILT:-}" = yes ] || KIT_ADDON_FEATURES="test-hooks" crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { tail -20 /tmp/addon.log; exit 1; }
[ -x target/release/vinput ] || cargo build -q --release -p vinput
D=$T/build/compositor-libs; mkdir -p "$D/rpms" "$D/root"
dnf download -q --setopt=cachedir="$D/cache" --destdir "$D/rpms" libseat-devel libseat systemd-devel libinput-devel libinput mesa-libgbm-devel mesa-libgbm libdrm-devel libevdev mtdev libwacom libgudev >/dev/null 2>&1
( cd "$D/root"; for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
  for l in usr/lib64/*.so*; do if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi; done
  sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null )
export LD_LIBRARY_PATH=$D/root/usr/lib64
( export PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig LIBRARY_PATH=$D/root/usr/lib64
  cd "$T/desktop/compositor" && cargo build -q --locked --profile checked --features test-hooks --bin rouge-compositor && mkdir -p "$K/target/compositor" && cp target/checked/rouge-compositor "$K/target/compositor/" ) > /tmp/comp.log 2>&1 || { tail -20 /tmp/comp.log; exit 1; }
bundle() { (cd $here/app && node "$K/packages/cli/node/cli.mjs" build --entry saidOnce.tsx --css app.css --out "dist/saidOnce.$1.mjs") > /tmp/app.log 2>&1 || { tail -20 /tmp/app.log; exit 1; }; }
bundle today
S=packages/components/src
cp $S/selectable.ts $S/segmentedControl.tsx /tmp/
sed -i 's|native.say(wrapRef.current, u.words);|void u.words;|' $S/selectable.ts
sed -i '/{said !== undefined ? <Said/d' $S/segmentedControl.tsx
bundle quiet
cp /tmp/selectable.ts /tmp/segmentedControl.tsx $S/
git fetch -q --depth 1 origin kit/reader-audit && git show FETCH_HEAD:kit/tests/tools/orca-walk.py > /tmp/orca_walk.py
git show FETCH_HEAD:kit/tests/tools/orca-walk.sh | sed -n '/^# Orca from Fedora/,/^echo "Orca:/p' > /tmp/orca.sh
. /tmp/orca.sh
rpm -q at-spi2-core orca 2>&1 | tr '\n' ' '; echo; uname -m
eval "$(tests/lib/session.sh start 1 pixman assistive)"
export PID_FILE=/tmp/reader.pid REAL_ORCA=$ORCA; echo 1 > $PID_FILE
cat > /tmp/orca_as_reader.py <<'PY'
import os, sys
open(os.environ["PID_FILE"], "w").write(str(os.getpid()))
os.execv(sys.executable, [sys.executable, os.environ["REAL_ORCA"], *sys.argv[1:]])
PY
export ORCA=/tmp/orca_as_reader.py
# The service manager's part in the compositor's check of who asks for keys.
cat > /tmp/manager.py <<'PY'
import os
from gi.repository import Gio, GLib
U = "/org/freedesktop/systemd1/unit/rouge_2dscreen_2dreader_2eservice"
XML = """<node><interface name="org.freedesktop.systemd1.Manager"><method name="Subscribe"/><method name="GetUnit"><arg type="s" direction="in"/><arg type="o" direction="out"/></method></interface>
<interface name="org.freedesktop.systemd1.Unit"><property name="FragmentPath" type="s" access="read"/><property name="DropInPaths" type="as" access="read"/></interface>
<interface name="org.freedesktop.systemd1.Service"><property name="MainPID" type="u" access="read"/></interface></node>"""
bus = Gio.bus_get_sync(Gio.BusType.SESSION)
manager, unit, service = Gio.DBusNodeInfo.new_for_xml(XML).interfaces
def call(c, sender, path, iface, method, args, inv):
    inv.return_value(GLib.Variant("(o)", (U,)) if method == "GetUnit" else None)
def get(c, sender, path, iface, name):
    if name == "FragmentPath": return GLib.Variant("s", "/usr/lib/systemd/user/rouge-screen-reader.service")
    if name == "DropInPaths": return GLib.Variant("as", [])
    return GLib.Variant("u", int(open(os.environ["PID_FILE"]).read().split()[0]))
bus.register_object("/org/freedesktop/systemd1", manager, call, None, None)
bus.register_object(U, unit, None, get, None)
bus.register_object(U, service, None, get, None)
Gio.bus_own_name_on_connection(bus, "org.freedesktop.systemd1", 0, None, None)
GLib.MainLoop().run()
PY
python3 /tmp/manager.py & manager=$!
dbus-monitor --address "$DBUS_SESSION_BUS_ADDRESS" > /tmp/bus.log 2>&1 & monitor=$!
sleep 1
for c in segmented table list grid; do
  for v in $variants; do
    ORCA_WALK=/tmp/orca_walk.py timeout 420 python3 $here/said_once.py $c $v /tmp/bus.log 2>/tmp/walk.err | cut -c1-900 > /tmp/walk.out
    cat /tmp/walk.out; grep -q "^PLACE" /tmp/walk.out || { echo "BROKEN $c $v"; tail -8 /tmp/walk.err | cut -c1-300; }
  done
done
kill $manager $monitor
tests/lib/session.sh stop
