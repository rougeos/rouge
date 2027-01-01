#!/usr/bin/env bash
# Temporary (T3006): measure_cursor.py over an engine that says what it was given.
set -euo pipefail
cd "$(dirname "$0")/../../.."
python3 - <<'PY'
p = "crates/web-cef/src/view.rs"
s = open(p).read()
old = "_custom: Option<&CursorInfo>) -> ::std::os::raw::c_int {\n"
new = old.replace("_custom", "custom") + """            if let Some(c) = custom.filter(|_| type_ == CursorType::CUSTOM) {
                let (w, h) = (c.size.width, c.size.height);
                if !c.buffer.is_null() && w > 0 && h > 0 {
                    let s = unsafe { std::slice::from_raw_parts(c.buffer as *const u8, (w * h * 4) as usize) };
                    eprintln!("MEASURE custom size={w}x{h} scale={} hot={},{} first={:?}", c.image_scale_factor, c.hotspot.x, c.hotspot.y, &s[..4]);
                }
            }
"""
assert old in s
open(p, "w").write(s.replace(old, new))
PY
sed 's/python3 packages\/web\/test\/web_cursors.py/python3 packages\/web\/test\/measure_cursor.py/' packages/web/test/web_cursors.sh > packages/web/test/measure_run.sh
bash packages/web/test/measure_run.sh
