# TEMPORARY (T2644): builds the apps, fetches Orca and listens. From kit/, after the hosted job's build:
#   bash packages/components/test/listen_t2644.sh PLACE...
K=$(pwd); T=$(git rev-parse --show-toplevel); CLI=$K/packages/cli/node/cli.mjs; here=packages/components/test
export LD_LIBRARY_PATH=$T/build/compositor-libs/root/usr/lib64
( set -e
  for a in shell installer; do (cd ../desktop/apps/$a && node "$CLI" build --entry src/main.tsx --css src/app.css --out dist/app.mjs); done
  (cd $here/app && node "$CLI" build --entry listened.tsx --css app.css --out dist/listened.mjs)
  (cd $here/app && node "$CLI" build --entry shell.tsx --css app.css --out dist/shell.mjs)
) > /tmp/apps.log 2>&1 || { tail -20 /tmp/apps.log; echo "FAIL build of the apps"; exit 1; }
git fetch -q --depth 1 origin kit/reader-audit && git show FETCH_HEAD:kit/tests/tools/orca-walk.py | sed 's/text, re.M)$/text, re.M | re.S)/' > $K/tests/tools/orca_walk_t2644.py
git show FETCH_HEAD:kit/tests/tools/orca-walk.sh | sed -n '/^# Orca from Fedora/,/^echo "Orca:/p' > /tmp/orca.sh
. /tmp/orca.sh
rpm -q at-spi2-core orca 2>&1 | tr '\n' ' '; echo; uname -m
eval "$(tests/lib/session.sh start 1 pixman assistive)"
export ROUGE_COMPOSITOR_TEST_READER_PID=/tmp/reader.pid REAL_ORCA=$ORCA; echo 1 > /tmp/reader.pid
cat > /tmp/orca_as_reader.py <<'PY'
import os, sys
open("/tmp/reader.pid", "w").write(str(os.getpid()))
os.execv(sys.executable, [sys.executable, os.environ["REAL_ORCA"], *sys.argv[1:]])
PY
export ORCA=/tmp/orca_as_reader.py
# The service manager's part in the compositor's check of who asks for keys.
cat > /tmp/manager.py <<'PY'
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
    return GLib.Variant("u", int(open("/tmp/reader.pid").read().split()[0]))
bus.register_object("/org/freedesktop/systemd1", manager, call, None, None)
bus.register_object(U, unit, None, get, None)
bus.register_object(U, service, None, get, None)
Gio.bus_own_name_on_connection(bus, "org.freedesktop.systemd1", 0, None, None)
GLib.MainLoop().run()
PY
python3 /tmp/manager.py & manager=$!
dbus-monitor --address "$DBUS_SESSION_BUS_ADDRESS" > /tmp/bus.log 2>&1 & monitor=$!
sleep 1
for place in "$@"; do
  case $place in
    *@*) variant=${place#*@}; place=${place%@*}
      python3 $here/listen_variants.py $variant && (cd ../desktop/apps/shell && node "$CLI" build --entry src/main.tsx --css src/app.css --out dist/app.mjs >/tmp/apps.log 2>&1) || { tail -20 /tmp/apps.log; echo "FAIL variant $variant"; continue; }
      echo "VARIANT $variant" ;;
    *) variant= ;;
  esac
  ORCA_WALK=$K/tests/tools/orca_walk_t2644.py timeout 420 python3 $here/listen_t2644.py $place 2>/tmp/walk.err | grep -E "^(HEARD|PLACE|BROKEN|READER)|Error|^ " | cut -c1-1500 > /tmp/walk.out
  cat /tmp/walk.out; [ -z "$variant" ] || git checkout -q ../desktop/apps/shell-questions/src/questionCard.tsx; grep -q "^PLACE" /tmp/walk.out || { echo "BROKEN $place"; tail -8 /tmp/walk.err | cut -c1-300; }
done
kill $manager $monitor
tests/lib/session.sh stop
