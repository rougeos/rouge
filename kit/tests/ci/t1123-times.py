"""Trial only (T1123): has the patched renderer say how long each part of its first compile takes."""
import sys
p = sys.argv[1]; s = open(p).read()
def r(a, b):
    global s
    assert s.count(a) == 1, a
    s = s.replace(a, b)
r("    let shaders = base.shaders.get_or_insert_with(|| {", "    let begun = std::time::Instant::now();\n    let shaders = base.shaders.get_or_insert_with(|| {")
r("    let make = |label, entry, blend| {\n        fullscreen_pipeline(", "    eprintln!(\"time: shader {:.1}\", begun.elapsed().as_secs_f64() * 1e3);\n    let make = |label, entry, blend| {\n        let begun = std::time::Instant::now();\n        let made = fullscreen_pipeline(")
r("                .blend(blend),\n        )\n    };", "                .blend(blend),\n        );\n        eprintln!(\"time: {label} {:.1}\", begun.elapsed().as_secs_f64() * 1e3);\n        made\n    };")
open(p, "w").write(s)
