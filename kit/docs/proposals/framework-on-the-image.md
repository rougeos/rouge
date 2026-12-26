# Proposal: the framework on the image, as elements (T257)

**State: built** (T257), as `os/elements/kit/`.

For the desktop's coordinator and the base system's coordinator. The background it takes as its example no longer draws the wallpaper, the
compositor does (T810). It follows `kit/docs/on-our-image.md` (T074), whose sections 1 and 3 hold the earlier measurements,
and it concerns the TEST and dev images only: the product images carry none of it, and the
image's lint checks that.

What an app needs at run time is small: `node` (already an element, `rouge/nodejs.bst`, T231),
the native module `kit_node_host.node`, our three font files, the launcher's few JavaScript
files, and the app's bundle. The bundle is one ESM file that already holds React, the reconciler,
the scheduler and our packages, so **no `node_modules` goes on the image**. The hard part is
building that bundle in a sandbox with no network.

## 1. The native module

**Sources.** The element `kit/node-host.bst` has three sources: our repository at a pinned commit
of `main` (`git_repo`), then `cargo-vendor` with `manifest: kit/Cargo.toml`, then the build. This
is the compositor element's shape (`rouge/compositor.bst`). The renderer's fork is a git
dependency of `kit/Cargo.lock` at its pin (today `ec0203aa`, 34 of the 482 packages). Cargo
vendors it with the rest. This was shown on `base/kit-element` (T074): 473 crates, 805 MB vendored,
fetch in 59 s on a hosted runner. The licence step is the compositor's: every vendored crate's
licence files, an index, and a failed build on a count mismatch.

**The compile.** The ~14 GB figure comes from our build machines. Measured on the image's own
runners (`ubuntu-24.04-arm`: 4 cores, 15.6 GiB, run 50415043560 and 50417611676) with
freedesktop-sdk's Rust and kit's release profile (`opt-level = "s"`, thin LTO, one codegen unit,
16 for `rune`), it took 9 to 14.5 min. The machine's lowest available memory was 6.4 GiB, so the
peak was about 9 GiB. x86_64 (`ubuntu-24.04`, 4 cores, 16 GB) is **not measured**.

**How to measure it before relying on it.** One job on a `base/` branch builds only this element
on both architectures, like `kit-element.yml`. It reads from the log the element's build time, the
runner's lowest available memory (sampled each second), and the sandbox's own record: peak
`rustc` and its crate, jobs, codegen units, rustc version. The fix that writes this record back
is fb64ba06. The levers, in order, if x86_64 does not fit:
1. `--jobs 1` for the last crate;
2. more codegen units for `rune` only (`CARGO_PROFILE_RELEASE_PACKAGE_RUNE_CODEGEN_UNITS`);
3. debug info is already off;
4. a swap file;
5. a larger runner for this one element.

**Cache and how often it rebuilds.** freedesktop-sdk's public cache gives the toolchain and the
libraries, nothing of ours. The element's key changes with its pinned commit, so it rebuilds only
when someone moves the pin, as with the compositor. A change under `kit/crates` or a weekly fork
rebase does not move the image until the pin moves. Recommended: its artifact gets a GitHub cache
entry of its own, `own-ARCH-kit-<hash>`, restored by prefix and saved under the kernel's guards.
This is what Node has; Node's step takes 30 s when restored (`os/docs/node.md`). A build that
does not move the pin then costs seconds, and one that does costs the compile once per
architecture.

Splitting the renderer from our crates into two elements, with cargo's target folder as an
artifact, is possible in principle (BuildStream's build root has the same path in both). It is
fragile, though: cargo's fingerprints, and a second copy of the crates. Do it only if the
measured compile makes pin moves painful.

**Licences: one item stops here.** In the module's dependency tree (404 packages without dev
ones, read with `cargo metadata --offline`) everything is permissive, with two exceptions:
- `r-efi` offers MIT and Apache, so it is fine.
- **`spellbook` 0.4.2, MPL-2.0**, reached through `rune` → `rune-spell`, the renderer's Hunspell
  spell checker. It sits behind the renderer's `hunspell` feature, which is on by default; kit
  takes the defaults. This is Q71 (is MPL-2.0 acceptable?), the owner's question, still open.

  The module element waits for that answer. The other route needs no owner answer: kit turns
  `hunspell` off for this build. Text fields then do no spell checking on Linux; macOS uses its
  own checker and is unaffected.

Elsewhere in the tree: Unicode-3.0 (ICU4X), Zlib, ISC, BSL-1.0 (Windows-only crates). Our fonts
are SIL OFL 1.1, as are fonts freedesktop-sdk already ships.

## 2. The JavaScript side

**At run time:** nothing from npm. React 19.3.1, react-reconciler 0.34.0 and scheduler 0.28.0
(MIT, 0.26, 1.8 and 0.12 MB unpacked) are inside each app's bundle. The launcher's own files
(`packages/cli/node`: `cli.mjs`, `launch.mjs`, `fonts.mjs`, `declaration.mjs`, `piece.mjs`, and
`react/node/addon.mjs`) use only `node:` modules; `build.mjs` and Vite are loaded only by the
`build` and `dev` commands.

**At build time** (what `kit-react build` imports, from the lock file):
- `esbuild` 0.28.2, MIT: a Go program; its npm package is a wrapper plus a prebuilt binary per
  platform (10 MB).
- `oxc-parser` 0.163.0, MIT: our style compiler's parser; a **Rust N-API binary** per platform
  (2.5 MB), with `@oxc-project/types`.
- `tailwindcss` 4.3.5, MIT, plain JavaScript.
- `magic-string` 1.5.0 with `@jridgewell/sourcemap-codec`, MIT.

Vite and its tree (rolldown, and lightningcss, which is MPL-2.0) are used for dev mode only and
stay out. TypeScript 7.0.2 in our lock is the Go port, used for type checks; it does not bundle.

**How TSX becomes JavaScript in the sandbox: the options**

| Option | Built from source, every input pinned (specs/07)? | Cost |
| --- | --- | --- |
| A. esbuild built from source with freedesktop-sdk's Go (`components/go.bst`; its only module is `golang.org/x/sys`, through the community plugins' `go_module` source, one line in `project.conf`), and oxc-parser's N-API binding built from oxc's source at the tag (cargo-vendor). The remaining pure-JS packages come as npm tarballs pinned by hash | Yes, to the same degree as freedesktop-sdk's release tarballs: a published npm tarball is the authors' built JavaScript, as a release tarball holds generated files. To be confirmed by the base system's coordinator | Two small compiles, build-only (nothing added to the image). oxc's crate tree is to be measured |
| B. The TypeScript compiler's published JavaScript | Yes, but it is not enough. It would be a second TypeScript (5.x or 6.x) beside our 7.0.2; it does not bundle; and it cannot run our style compiler, which needs oxc-parser anyway | Low, and leaves the job half done |
| C. Bundles made by our CI, taken in as files pinned by hash | No: an input built outside the image build, the same class as the prebuilt Node that was refused | Lowest |

**Recommendation: A, as the first stage and as the lasting answer.** C is a fallback for the TEST
image only, and only if oxc's binding from source takes long to get right, with the base system's
coordinator's agreement. The proof that A is right: the bundle built in the sandbox is
byte-identical to the one `kit-react build` makes from the same commit on a build machine.

**npm packages as pinned sources.** Six pure-JS tarballs are needed, plus the JS wrappers of
esbuild and oxc-parser, so eight `remote` sources. Their URLs and hashes are generated from
`package-lock.json` by a small script of ours, and a check fails if the element and the lock
disagree. The lock pins each tarball by SHA-512, and BuildStream's `remote` source wants a SHA-256
ref, which the script computes once per update. No plugin is needed at this count. A
`package-lock` source plugin of ours under MIT, like cargo-vendor, is worth it only if the list
grows past a few dozen. Our own packages (`@rouge-kit/*`) come from the repository source and are
linked into a `node_modules` built in the sandbox.

## 3. The layout under `/usr`

| Path | What | Shared |
| --- | --- | --- |
| `/usr/bin/node` | Node (T231) | by everything |
| `/usr/lib/rouge/kit/kit_node_host.node` | the native module | by every app |
| `/usr/lib/rouge/kit/fonts/` | Inter and Fira Code with their licences | by every app |
| `/usr/lib/rouge/kit/kit-react.mjs` | the launcher's files, bundled into one file by esbuild at build time | by every app |
| `/usr/bin/kit-react` | a shell script: `exec /usr/bin/node /usr/lib/rouge/kit/kit-react.mjs "$@"`, with `KIT_ADDON` and the font variables set | by every app |
| `/usr/lib/rouge/apps/<name>/` | an installed app: its `package.json` (the declaration) and `dist/app.mjs` | no: React is in each bundle (about 0.3 MB an app) |
| `/usr/share/licenses/rouge-kit/` | our licence, the crates', the fonts' | |

The app folder is the one `kit-react shell-piece` already writes into commands
(`/usr/lib/rouge/apps/background`). The framework's folder sits beside it. App-skeleton option (d)
writes `/usr/lib/kit`; `/usr/lib/rouge/kit` is proposed so that all of ours sits under one name.

**What this needs from T245 (the shared piece's form), without deciding it.** The same three
elements (the module, the fonts, the launcher) with their prefix as a variable, so that a
`flatpak_image` element can later pack them under `/app` or an extension's folder. Node is the one
element both use (app-skeleton section 4's constraint). Nothing here depends on which form T245
chooses.

## 4. The background as the first installed piece

An element `kit/apps/background.bst` builds the background app with the toolchain of section 2.
It installs `package.json` and `dist/app.mjs` in `/usr/lib/rouge/apps/background/`. It then runs,
at build time:
`kit-react shell-piece --name background --installed /usr/lib/rouge/apps/background --order 10 --out %{install-root}/usr/share/rouge/shell.d/background.shell`,
followed by `chmod 0644`. Files in an artifact belong to root, which the compositor requires. It
depends on the launcher element at run time.

## 5. Stages

Each stage is a `base/` branch the base system's coordinator can merge alone, for the TEST and dev
images only, with the lint extended to the product images.

| Stage | What | Proves | Adds to the image |
| --- | --- | --- | --- |
| 1 | `kit/node-host.bst`: the module, the fonts and the licences, with its own cache entry. **Waits on Q71** (or on turning `hunspell` off) | build time and peak memory on both architectures; a TEST check that `node` loads the module in the booted image | about 40 MB (module, measured 39.9 MB arm64) + 2 MB fonts + licences |
| 2 | The build toolchain: esbuild from Go, oxc's binding from Rust, the npm tarballs; build-only | the background's bundle built in the sandbox equals the build machine's, byte for byte | nothing |
| 3 | The launcher: `/usr/bin/kit-react` and `kit-react.mjs` | in a VM, `kit-react start --app` runs an installed test app that draws its color (a G-test, by picture) | under 0.5 MB |
| 4 | The background as a piece, with its generated declaration | `rouge-session start dev --compositor rouge` shows the background with nothing copied by hand (G6 extended, with a picture) | under 1 MB |

Stages 1 and 2 are independent and can go in parallel. Stage 3 needs both. After stage 4 these are
still done by hand or not at all: other apps (the canvas, Tasks) are not on the image; dev mode
(Vite) is not on the image; web views (CEF) need their own plan; there is no cursor theme; Noto
Sans and Noto CJK are missing (on-our-image.md section 1).

## 6. Open choices

| Choice | Whose | Recommendation |
| --- | --- | --- |
| Q71: `spellbook` (MPL-2.0) in the module, or the renderer's `hunspell` feature off on the image | owner | ask Q71 now; until the answer, stage 1 does not start. Turning `hunspell` off on Linux images is the fallback, at the cost of no spell checking there |
| Whether published npm tarballs count as source under specs/07 | base system | yes, as release tarballs do, with the lock's hashes as pins |
| Enabling `go_module` from the community plugins for esbuild | base system | yes; one line, a plugin we already pin |
| An own cache entry for the module (`own-ARCH-kit-`) | base system | yes, as Node |
| x86_64's runner, if the measurement does not fit 16 GB | base system | the levers of section 1 first, then a larger runner for this element only |
| `/usr/lib/rouge/kit` against `/usr/lib/kit` | desktop | `/usr/lib/rouge/kit` |
| The launcher as one bundled file against a small `node_modules` | desktop | one file: nothing for Node to resolve at start |
