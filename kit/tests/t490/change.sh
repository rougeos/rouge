# T490, a trial: the backend with an outer shadow kept outside its box, built to $1.
set -eu
python3 - <<'P'
p = "crates/backend-rune/src/paint.rs"
s = open(p).read()
old = "color: cv(&sh.color, dark), inset: sh.inset })\n    }\n"
assert s.count(old) == 1
s = s.replace(old, old + "    if s.shadow.iter().flatten().any(|sh| !sh.inset && sh.color.resolve(dark).a > 0) {\n        e = e.shadow_outside()\n    }\n")
open(p, "w").write(s)
P
KIT_ADDON=$1 crates/node-host/build-addon.sh > /tmp/build.log 2>&1 || { grep -E '^error' -A 14 /tmp/build.log | head -60; exit 1; }
