# T490, a trial: the smallest case, the surfaces with their shadows and without, and the change.
set -u
bad=0
snap() { local out=$1; shift; timeout --kill-after=10 600 node packages/canvas/node/cli.mjs snapshot "$@" --out "$out" > "$out.log" 2>&1 || { echo "snapshot $out: exit $?"; tail -8 "$out.log"; bad=1; }; }
echo "built: ${KIT_BUILT:-no}"
[ "${KIT_BUILT:-no}" = yes ] || crates/node-host/build-addon.sh > /tmp/build0.log 2>&1 || { tail -20 /tmp/build0.log; exit 1; }
for s in 1 2; do snap /tmp/a$s packages/components --only "Shadows: inside a box" --scale $s; node packages/components/test/shadows-inside.mjs /tmp/a$s $s || bad=1; done
surfaces() { snap /tmp/$1-c packages/components --only "$ONLY" --scale 2; snap /tmp/$1-p apps/prototypes --only "$ONLY" --scale 2; }
ONLY="Menu,Popover,Dialog,Tooltip,Select,Quick,Materials,launcher,Sidebar: scroll fade,Window edge,Emoji picker,window layout,Buttons on a material,Desktop"
surfaces before
bash tests/t490/change.sh /tmp/changed.node || exit 1
for s in 1 2; do KIT_ADDON=/tmp/changed.node snap /tmp/b$s packages/components --only "Shadows: inside a box" --scale $s; echo "== changed"; node packages/components/test/shadows-inside.mjs /tmp/b$s $s /tmp/a$s || bad=1; done
# The same entries with no shadow at all: a surface whose inside does not move shows none of its own.
sed -i -E 's/^(  --shadow-(2xs|xs|sm|md|lg|xl|menu|floating|dialog|window|window-inactive)): .*;$/\1: 0 0 0 0 transparent;/' design/theme.css
grep -cE '^  --shadow-.*0 0 0 0 transparent' design/theme.css
surfaces none
for p in c p; do node packages/components/test/shadows-surfaces.mjs /tmp/before-$p /tmp/none-$p 2 "NO-SHADOW-$p" --nodes; done
mkdir -p "$KIT_JOB_FILES"; cp -r /tmp/a2 "$KIT_JOB_FILES/inside-before"; cp -r /tmp/b2 "$KIT_JOB_FILES/inside-after"
exit $bad
