# Tiwi, vendored with one patch

`tiwi/` holds three source files of Tiwi 4.0.0 (a public library, github.com/baqhub/tiwi, MIT;
its licence is `tiwi/LICENSE`), with `tiwi-core-entry.patch` applied. The package's styled
components (`src/index.ts`) are Tiwi's own component code running on our elements.

## What the patch changes

Tiwi merges a component's classes (base, then each active variant, then the inline `className`)
with a class-merging library it imports. We never merge class strings at run time: the build
step has already compiled every class string into a style object, and the merge combines those
objects property by property. So the patch:

- makes the merge a parameter of `buildTiwiBase(createElement, merge)` and `buildTiwi`, with a
  `TiwiMergeFunction` type;
- has the web and native entries pass the library's merge as before, so their behaviour does not
  change;
- adds a `tiwi/core` entry that exports `buildTiwiBase` and the types, for renderers that supply
  their own element factory and merge.

It is 124 lines, written to be offered upstream as it is. Until it is accepted we carry it here.

## Why a vendored copy and not the npm package

The npm package ships only its compiled bundles, not the source the patch applies to. Carrying
the patch against the package would mean patching compiled output at install time (a different
diff from the one we would offer upstream, and an install script, which our installs do not
run). Three source files are small; a copy is reproducible and needs nothing at install.

The only other difference from upstream: the vendored files import each other as `./x.ts`
where upstream uses its `#/x.ts` alias.

## Checking it

    vendor/check-tiwi.sh            # downloads the 4.0.0 source, applies the patch, compares
    vendor/check-tiwi.sh CHECKOUT   # the same against a local checkout of 4.0.0

When the change is upstream: depend on the released `tiwi` package, import `buildTiwiBase` from
`tiwi/core`, and delete this folder.
