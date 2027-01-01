#!/usr/bin/env python3
"""Stage 7: makes one one-line C++ change in WORK/src, so that the rebuild that
follows is measured. `source`: a file of content/. `header`: a header of
content/'s public face that much includes; the line changes no code, and the
build still compiles every file that reads the header.

    python3 -I change.py WORK source|header|d8-source|d8-header
"""
import os
import sys

CHANGES = {
    "source": ("content/browser/renderer_host/render_process_host_impl.cc",
               "namespace { __attribute__((used)) int MeasureRebuildProbe() { return 1; } }\n"),
    "header": ("content/public/browser/web_contents.h",
               "inline constexpr int kMeasureRebuildProbe = 1;\n"),
    # The same two for the small target, d8.
    "d8-source": ("v8/src/d8/d8.cc",
                  "namespace { __attribute__((used)) int MeasureRebuildProbe() { return 1; } }\n"),
    "d8-header": ("v8/include/v8-isolate.h",
                  "inline constexpr int kMeasureRebuildProbe = 1;\n"),
}


def main(work, kind):
    name, line = CHANGES[kind]
    path = os.path.join(work, "src", name)
    with open(path) as f:
        text = f.read()
    if line in text:
        sys.exit(f"{name} is changed already")
    if kind.endswith("header"):
        # Before the last #endif, the include guard's.
        cut = text.rindex("#endif")
        text = text[:cut] + line + text[cut:]
    else:
        text += line
    with open(path, "w") as f:
        f.write(text)
    print(f"changed {name}: {line.strip()}")


if __name__ == "__main__":
    main(*sys.argv[1:])
