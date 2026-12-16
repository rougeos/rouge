#!/usr/bin/env python3
"""Applies the "core entry" change to a checkout of Tiwi 4.0.0 (github.com/baqhub/tiwi, MIT).

    make-patch.py TIWI_CHECKOUT

The change: `buildTiwiBase` takes the class merge as a parameter instead of importing `cn`; the
web and native entries pass `cn` as before (no change in behaviour); a new `tiwi/core` entry
exports `buildTiwiBase` and the types, so another renderer can supply its own element factory and
merge. `tiwi-core-entry.patch` is the resulting diff.
"""
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
t = (root / "src/tiwi.ts").read_text()
t = t.replace('import {cn} from "cn";\n', "")
t = t.replace('''type JSXFunction = (
  type: ComponentType,
  props: Record<string, any> | undefined | null
) => ReactNode;
''', '''type JSXFunction = (
  type: ComponentType,
  props: Record<string, any> | undefined | null
) => ReactNode;

/**
 * Merges the class values of a component, in declaration order (base and
 * variant segments, then the inline `className`), into the value handed to the
 * element's `className`. The web and native entries pass `cn`; another
 * renderer can pass its own (for example one that merges compiled style
 * objects by property).
 */
export type TiwiMergeFunction = (
  classNames: ReadonlyArray<string | undefined>
) => unknown;
''')
t = t.replace("export function buildTiwiBase(createElement: JSXFunction): TiwiFunction {",
              "export function buildTiwiBase(\n  createElement: JSXFunction,\n  merge: TiwiMergeFunction\n): TiwiFunction {")
t = t.replace("return cn([...allClassNames, className]) || undefined;", "return merge([...allClassNames, className]);")
t = t.replace("export function buildTiwi(createElement: JSXFunction): Tiwi {\n  const tiwiBase = buildTiwiBase(createElement);",
              "export function buildTiwi(\n  createElement: JSXFunction,\n  merge: TiwiMergeFunction\n): Tiwi {\n  const tiwiBase = buildTiwiBase(createElement, merge);")
assert "cn(" not in t and "merge: TiwiMergeFunction" in t and "buildTiwiBase(createElement, merge)" in t
(root / "src/tiwi.ts").write_text(t)

for f, fn in (("index.ts", "buildTiwi"), ("native.ts", "buildTiwiBase")):
    s = (root / "src" / f).read_text()
    s = s.replace('import {jsx} from "react/jsx-runtime";', 'import {cn} from "cn";\nimport {jsx} from "react/jsx-runtime";')
    s = s.replace(f"{fn}(jsx);", f"{fn}(jsx, classNames => cn(classNames) || undefined);")
    assert "cn(classNames)" in s
    (root / "src" / f).write_text(s)

(root / "src/core.ts").write_text('''// Entry for other renderers: Tiwi's component builder, with the element factory
// and the class merge supplied by the caller, and Tiwi's types.
export {buildTiwiBase} from "#/tiwi.ts";
export type {TiwiMergeFunction} from "#/tiwi.ts";
export * from "#/types.ts";
''')

p = (root / "package.json").read_text()
p = p.replace('''      "native": [
        "./dist/native.d.cts"
      ]''', '''      "native": [
        "./dist/native.d.cts"
      ],
      "core": [
        "./dist/core.d.cts"
      ]''')
p = p.replace('''    "./native": {
      "import": "./dist/native.mjs",
      "require": "./dist/native.cjs"
    },''', '''    "./native": {
      "import": "./dist/native.mjs",
      "require": "./dist/native.cjs"
    },
    "./core": {
      "import": "./dist/core.mjs",
      "require": "./dist/core.cjs"
    },''')
assert '"./core"' in p
(root / "package.json").write_text(p)

v = (root / "vite.config.ts").read_text()
v = v.replace('      native: "src/native.ts",\n', '      native: "src/native.ts",\n      core: "src/core.ts",\n')
assert "core:" in v
(root / "vite.config.ts").write_text(v)
