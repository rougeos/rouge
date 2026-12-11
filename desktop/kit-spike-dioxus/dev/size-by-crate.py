#!/usr/bin/env python3
"""Attribute an unstripped binary's code and data symbols to crates (cargo-bloat
style, from `nm`). Needs a binary with symbols, e.g. dx's desktop-dev build or a
release build with CARGO_PROFILE_RELEASE_STRIP=false. With LTO, inlining moves
code between crates, so treat shares as approximate.

  dev/size-by-crate.py BINARY [top N]
"""
import collections
import re
import subprocess
import sys

GROUPS = [
    ("CSS engine (Stylo and its Servo crates)", r"^(style|stylo\w*|selectors|cssparser\w*|servo_arc|to_shmem\w*|malloc_size_of\w*|string_cache|precomputed_hash|style_traits|stylo_atoms)$"),
    ("HTML parsing (html5ever, xml5ever)", r"^(html5ever|xml5ever|markup5ever\w*|tendril)$"),
    ("Blitz DOM, layout glue, paint, shell", r"^blitz\w*$"),
    ("Layout (Taffy)", r"^taffy$"),
    ("Text (Parley, fontique, harfrust, skrifa, swash, ICU)", r"^(parley\w*|fontique|harfrust|skrifa|read_fonts|swash|icu_\w+|zerovec\w*|yoke\w*|unicode_\w+|font_types|zerotrie|tinystr|writeable|litemap|fontconfig\w*)$"),
    ("GPU renderer (wgpu, naga, vello GPU)", r"^(wgpu\w*|naga|vello_gpu\w*|ash|gpu_\w+|anyrender_vello_gpu|wgpu_context|glow|khronos\w*)$"),
    ("CPU renderer (vello_cpu, softbuffer)", r"^(vello_cpu|vello_common|anyrender_vello_cpu|softbuffer|fearless_simd|rayon\w*|crossbeam\w*)$"),
    ("Images, SVG (image, png, usvg, resvg...)", r"^(image|png|zune\w*|usvg|resvg|tiny_skia\w*|anyrender_svg|kurbo|peniko|fdeflate|miniz_oxide|flate2|gif|jpeg\w*|webp|rav1e|ravif|avif\w*|exr|qoi|tiff|weezl|imagesize|svgtypes|roxmltree|simplecss|data_url|bytemuck)$"),
    ("Windowing and input (winit, wayland, xkb)", r"^(winit\w*|wayland\w*|smithay\w*|sctk\w*|xkbcommon\w*|xkeysym|calloop\w*|x11\w*|raw_window_handle|keyboard_types|cursor_icon|dpi)$"),
    ("Accessibility (AccessKit, zbus)", r"^(accesskit\w*|zbus\w*|zvariant\w*|atspi\w*|async_\w+|futures\w*|event_listener\w*|blocking|polling|async_io)$"),
    ("Dioxus (core, html, signals, hooks)", r"^(dioxus\w*|generational_box|subsecond\w*|manganis\w*|const_serialize\w*)$"),
    ("SQLite (bundled) and livedb", r"^(rusqlite|libsqlite3_sys|livedb|sqlite3)$"),
    ("Rust std and core", r"^(std|core|alloc|hashbrown|compiler_builtins|memchr|gimli|addr2line|object|miniz_oxide|rustc_demangle)$"),
    ("App (demo)", r"^(demo|rouge_dx_demo|minimal)$"),
]


UTILITY = {"core", "alloc", "std", "hashbrown", "smallvec", "arrayvec", "indexmap", "bitflags", "impl", "dyn",
           "serde", "serde_core", "once_cell", "parking_lot", "lock_api", "thin_vec", "either", "itertools"}


def crate_of(sym):
    """The first non-utility crate named in the symbol, so a generic like
    core::ptr::drop_in_place<style::Foo> counts for `style`."""
    names = re.findall(r"(?<![A-Za-z0-9_:])([a-z_][a-z0-9_]*)::", sym)
    for n in names:
        if n not in UTILITY:
            return n
    if names:
        return names[0]
    if sym.startswith("sqlite3"):
        return "sqlite3"
    return "?"


def main():
    binary = sys.argv[1]
    top = int(sys.argv[2]) if len(sys.argv) > 2 else 25
    out = subprocess.run(["nm", "-S", "--size-sort", "-C", binary], capture_output=True, text=True, check=True).stdout
    per_crate = collections.Counter()
    for line in out.splitlines():
        parts = line.split(" ", 3)
        if len(parts) < 4:
            continue
        size = int(parts[1], 16)
        per_crate[crate_of(parts[3])] += size
    total = sum(per_crate.values())
    groups = collections.Counter()
    for crate, size in per_crate.items():
        for name, rx in GROUPS:
            if re.match(rx, crate):
                groups[name] += size
                break
        else:
            groups["other or unattributed"] += size
    print(f"symbols total: {total / 1e6:.1f} MB (file size includes more: unwind tables, relocations, strings)\n")
    print("| group | MB | share |")
    print("|---|---|---|")
    for name, size in groups.most_common():
        print(f"| {name} | {size / 1e6:.1f} | {100 * size / total:.0f} % |")
    print(f"\ntop {top} crates:")
    for crate, size in per_crate.most_common(top):
        print(f"  {crate:28} {size / 1e6:6.2f} MB")


if __name__ == "__main__":
    main()
