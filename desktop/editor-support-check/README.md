# Editor support inside `rsx!`, and the Korean rendering bug

Two independent checks, run on 2026-12-14 in an OrbStack Fedora 44 aarch64 machine.

1. Does Dioxus's `rsx!` macro meet the owner's bar for a UI macro ([D52](../../decisions/D052-ui-languages-tsx-and-checked-rust.md)): "autocomplete and typecheck" inside it?
2. Is the Korean rendering bug in the Dioxus and Xilem proofs a text-engine bug, or a font on the machine?

## Check 1: rust-analyzer inside `rsx!`

**Overall verdict: `rsx!` partly passes. Autocomplete works inside it for elements, attributes, events, components, props and ordinary Rust expressions, and is checked per element. Type checking is real and complete, because Dioxus 0.8 expands `rsx!` into typed builder calls, so every mistake we tried was caught. But inside the macro, every error arrives only from `cargo check` when the file is saved, never as you type, and one class of mistake (a wrong prop type) is reported against the whole 40-line `rsx!` block. The gap to plain Rust in the same editor is smaller than it sounds. In plain Rust, rust-analyzer reported only syntax errors as you type; type errors also waited for the save. The gap to TSX in a TypeScript editor is large: there, every error below is underlined on the right token within a fraction of a second of typing.**

My reading of the bar: if "type checking" means "the compiler catches the mistake and points at it after a save", `rsx!` passes, with the one bad span. If it means "the editor underlines it as I type", as TypeScript does, it fails. But it fails for all Rust code in this setup, not only for `rsx!`.

Setup: rust-analyzer 1.100.1, from rustup for the toolchain the spike pins (current stable). It was driven over LSP by `lsp/check.py`, a small client of our own, so every number can be reproduced. It ran on the Dioxus spike (`origin/spike/kit-dioxus`, Dioxus 0.8.0-alpha.4) with the style spike's crates (`origin/spike/style`, with `tw!`) added to the same workspace. The baseline was a 30-line builder-style view on gtk4-rs (`lsp/builder_baseline.rs`), added to the gtk-rs proof's workspace, whose build cache was already in the machine. The Xilem proof's cache is in the machine where another agent was building, so it was not used. Edits were made in scratch copies, never in the spikes. Raw responses are under `results/lsp*/`.

### Completion (position inside `rsx!`, what an editor would show after filtering by the typed prefix)

| What | Typed | Result | Verdict |
|---|---|---|---|
| Element name, at the top of `rsx!` | `butt` | `button` first, with its type and an MDN link in the docs | works |
| Element name, inside an element that already has attributes | `butt` (as a new child line) | only attribute names; no element names | **no** |
| Attribute name on `<button>` | `cla` | `class` first, then other attributes that start with `c` | works |
| Attribute not valid on `<button>` | `plac` | nothing: `placeholder` is not offered for a button | works (checked per element) |
| Event handler | `ondbl` | `ondblclick`, `ondoubleclick` | works |
| Event handler | `on` | 101 events, alphabetical; typing more narrows them | works |
| Component name | `TaskR` | a `TaskRow {…}` snippet first, then the function | works |
| Component prop | `TaskRow { sel` | `selected: bool` only | works |
| Component props, empty braces | `TaskRow { }` | `task`, `selected`, mixed with builder noise (`into`, `render_fn`, `spawn`, `super_into`) | partly |
| Variable in an attribute expression | `disabled: cou` | `count: Signal<i32>` first | works |
| Method on a signal in a handler | `count.se` | `set` first | works |
| Method inside a closure block | `loading.se` | `set` first | works |
| Method on the event parameter | `e.val` | `value() -> String` first | works |
| Variable inside a format string, `"Clicked {cou}"` | `cou` | no result at all | **no** |
| Same call outside `rsx!` (baseline) | `notes.re` | `read` first | works |
| Builder baseline: widget, builder method, event, variable, method in a closure | `gtk::Butt`, `.css_cla`, `.connect_cli`, `cou`, `label.set_la` | expected item first each time | works |

`results/lsp-native/completion.json` and `results/lsp-builder/completion.json` have the top items for each case. The server returns long lists (200 to 1,500 items); the editor filters them. Our rank applies the same prefix filter and `sortText` order a VS Code-like client uses.

### Hover and go-to-definition

| Target | Hover | Definition | Verdict |
|---|---|---|---|
| Element `button` | `const button: ElementBuilder<ButtonElement, …>`, "Build a `<button>` element", MDN link | `dioxus-html/src/elements.rs`, the `button {` entry (plus the `html` enum) | works |
| Attribute `class` | the trait method, with generic noise: `fn class<__DioxusAttributeMarker, __DioxusAttributeValue>(self, value: …)` | 5 targets: the right one (`attribute_groups.rs`, `class;`) among 4 irrelevant ones (crate root, module root, a trait) | partly |
| Event `onclick` | the signature of `onclick_with_explicit_closure` (a different name), with the `MouseData` event type | `events/generated.rs`, `onclick => click,` | partly |
| Component `TaskRow` | its signature and its doc comment | its `fn TaskRow(...)` line | works |
| Prop `selected:` | the generated builder method, `fn selected(self, selected: bool)`, with generic noise | the component's signature line, plus the props macro and `#[component]` | partly |
| Variable, signal method, closure parameter, method on it | exact type and docs, same as outside the macro | correct | works |
| Variable in a format string | wrong: hover shows "extern crate std" | 3 targets, one of them correct | partly |
| `tw!("...")` class string | nothing | nothing | no |
| Builder baseline (widget, builder method, event, closure variable, method) | exact types and docs | correct, single target | works |

### Diagnostics

Each mistake was typed into a real demo file, three runs each. "As you type" means a change without saving: the result is what rust-analyzer's own analysis published. "On save" means `cargo check`, which rust-analyzer runs on save (its default). The time is from save to the end of the check, with a warm cache.

| Mistake | As you type | On save: span | On save: message | Check time (3 runs) | Verdict |
|---|---|---|---|---|---|
| Misspelt attribute (`clas:`) | nothing | exactly `clas` | "no method named `clas` found for struct `ElementBuilder<Tag, Attributes, Children>`", help: "there is a method `class` with a similar name". It also says the full type name was written to a file in the target directory | 2.4, 1.2, 0.6 s | works, on save |
| Misspelt element (`hh1`) | nothing | exactly `hh1` | "no variant, associated function, or constant named `hh1` found for enum `html`", help: "there is an associated constant `h1`" | 0.8, 0.8, 0.6 s | works, on save |
| Misspelt prop (`selectd:`) | nothing | exactly `selectd` | "no method named `selectd` found for struct `TaskRowPropsBuilder<…>`", help: "there is a method `selected`" | 0.6, 0.8, 1.6 s | works, on save |
| Missing required prop (`selected`) | nothing | the component's `{ … }` braces | an error "this method takes 1 argument but 0 arguments were supplied: argument of type `TaskRowPropsBuilder_Error_Missing_required_field_selected` is missing", and a warning "use of deprecated method `build`: Missing required field selected" | 1.6, 1.6, 2.0 s | works, on save; message readable only once you know the trick |
| Wrong prop type (`selected: "yes"`) | nothing | **the whole `rsx!` block (lines 35 to 76)**, not the prop | "mismatched types: expected `bool`, found `&str`", plus three confusing "`match` arms have incompatible types" errors, plus one in a Dioxus source file (`dioxus-vdom/src/hotreload_utils.rs`) | 1.2, 1.4, 1.6 s | **partly: right message, wrong place** |
| Type error in an expression (`count() == "zero"`) | nothing | exactly `==` | "can't compare `{integer}` with `&str`" | 2.0, 3.6, 2.4 s | works, on save |
| Syntax error in an expression (`count += ,`) | nothing | exactly `,` | "expected an expression", plus a misleading warning "unused import `Duration`": the failed block no longer expands | 2.0, 0.8, 0.6 s | works, on save |
| Syntax error in the macro's own syntax (`class "card row"`) | nothing | exactly `class` | "Attributes must be separated by commas. Did you forget a comma?" (the colon was missing), and "cannot find value `class`" | 1.2, 0.8, 1.0 s | works, on save; message slightly off |
| **Baseline, plain Rust:** type error `let _x: u32 = "text"` | nothing | exact | "mismatched types: expected `u32`, found `&str`" | 1.8, 0.6, 0.4 s | on save only, like `rsx!` |
| **Baseline, plain Rust:** syntax error `1 + ;` | **yes, in 0.02 s** | exact | "Syntax Error: expected expression" | | as you type |
| **Baseline, plain Rust:** unknown method `count.sett(1)` | nothing | (not saved) | | | |
| **Builder baseline (gtk4-rs):** misspelt builder method, wrong argument type, type error in a closure | nothing | exact token each time (`css_clases`, `"8"`, `"one"`) | standard rustc messages, with a "similar name" help for the misspelling | 12.3 (first), 0.6, 1.2 s; 0.4 to 1.4 s; 3.1, 0.4, 0.4 s | on save only |
| **Builder baseline:** syntax error `spacing(8,,)` | **yes, in 0.002 to 0.02 s** | exact | "expected expression" | | as you type |

The same native runs with rust-analyzer's experimental diagnostics turned on (`results/lsp-native-experimental/`, `results/lsp-builder-native-experimental/`) gave the same result: no native type, name or prop diagnostics anywhere, and native syntax errors only outside `rsx!`. So:

- **Syntax errors** are the one place `rsx!` loses against plain Rust and builder code: there they are underlined as you type; inside `rsx!` they wait for the save.
- **Type and name errors** waited for the save in all three styles in our runs. We could not find why rust-analyzer's own type-mismatch and unresolved-method diagnostics stayed silent even in plain Rust with experimental diagnostics on. Our client may be missing a setting; an editor session might do better. This affects the baseline as much as `rsx!`, and does not change the comparison.
- **On-save latency** was 0.4 to 3.6 s once warm, close for `rsx!` and the builder baseline.

### Formatting

- **rustfmt** (and rust-analyzer's format command, which calls it) **does not format `rsx!` contents.** Worse, with one mis-indented line inside the macro, it shifted the whole 70-line block two spaces right and left the mess in place (`results/format-rustfmt.diff`, `results/lsp/format-lsp.json`). Rust outside the macro was formatted normally. Verdict: no.
- **`dx fmt`** formats `rsx!`: it fixed spacing and indentation in the messed-up block (`results/format-dxfmt.diff`). On the untouched demo file it also rewrote a one-line `if … { } else { }` child into five lines (`results/format-dxfmt-original.diff`): the spike's code was never run through it. Verdict: works, as a separate tool. The Dioxus CLI was not installed. `dxfmt/` is a 20-line stand-in that makes the same two library calls `dx fmt` makes (`dioxus-autofmt` 0.8.0-alpha.4, `try_fmt_file` then `apply_formats`; read from the CLI's source).

### Rename

| Rename | Result | Verdict |
|---|---|---|
| Component, from its definition or from a use in `rsx!` | definition and the use in `rsx!` both renamed | works |
| Prop, from the component's parameter | parameter, the use in `rsx!`, and the use in the component's body all renamed | works |
| Prop, from its use in `rsx!` | use in `rsx!` and the parameter renamed, **but not the use in the component's body** (`if selected`): the result does not compile | **partly: breaks the code** |

### Cost of analysis

| | Dioxus workspace (`rsx!`) | gtk4-rs workspace (builder baseline) |
|---|---|---|
| First start, cold check cache: until rust-analyzer is idle | 238 s (227 s of it building build scripts and proc macros) | 16 s (the gtk-rs proof had already built its build scripts and proc macros in that target directory) |
| First `cargo check` after that | 53 s more (292 s in total) | 54 s more (70 s in total) |
| Restart, warm | 7.4 s to idle | not measured |
| rust-analyzer memory when idle | 3.5 to 3.8 GB resident, plus two proc-macro servers (130 MB and 90 MB peak) | 1.6 GB, plus 47 MB and 41 MB |

Cargo ran with `CARGO_BUILD_JOBS=2` on a machine shared with another build, so the cold numbers are upper bounds. Both workspaces are full apps (the Dioxus one includes Blitz, Stylo and Vello), so the memory figures compare the stacks, not the macro alone.

**Proc-macro expansion errors:** none. The rust-analyzer logs (warn level) had only file-watcher warnings and garbage-collection timing, plus one "overlapping edits for same file" error during the formatting/rename phase. No `unresolved-proc-macro` diagnostics were published.

### `tw!("...")` class strings

| Item | Result | Verdict |
|---|---|---|
| Completion of a class name inside `tw!("…")` | nothing | no |
| Completion inside a plain `class: "…"` string | nothing | no |
| Hover or definition on a class | nothing | no |
| Unknown class `text-mutd` | on save only: error on the whole string literal, "unknown utility class `text-mutd` (not generated by the kit's stylesheet)"; no position within the string; nothing as you type | partly |

### What the Dioxus editor extension adds (desk check, not installed)

The VS Code extension "Dioxus" (DioxusLabs, version 0.7.3 on the marketplace page) lists four features: "Auto-format RSX", "Format RSX", "Convert HTML to RSX" and "Convert HTML to Dioxus Component". It lists no completion, hover or diagnostics. Everything above that works comes from rust-analyzer expanding the macro, and the extension adds formatting on save and HTML conversion only.

### What a developer loses compared with TSX in a TypeScript editor

- **No errors while typing inside `rsx!`.** Even syntax errors wait for a save and a `cargo check` (about 1 to 4 s warm, about 5 minutes on a cold cache). TypeScript underlines every case in the table within a fraction of a second, without saving.
- **A wrong prop type is reported on the whole `rsx!` block**, with three misleading "match arms" errors around it. TSX points at the attribute.
- **Messages speak the expansion's language.** `ElementBuilder<Tag, Attributes, Children>`, `TaskRowPropsBuilder<__RenderFn, __ComponentMarker, …>`, `TaskRowPropsBuilder_Error_Missing_required_field_selected`. TSX says "Property 'selected' is missing in type …".
- **Hover and go-to-definition are noisier**: generic marker parameters, a differently named method for events, several definition targets for an attribute.
- **No completion of child element names** once an element has attributes, and **none inside format strings** (`"{count}"`), where TSX's `{count}` is an ordinary expression.
- **Rename of a prop from its use site breaks the code.** TypeScript renames every reference.
- **rustfmt does not format `rsx!` and can shift it**; a second formatter (`dx fmt`, or the extension) is needed. Prettier formats TSX as part of the file.
- **Class strings are unchecked in the editor.** `tw!` catches unknown classes at build time, on the whole string; Tailwind's TypeScript tooling completes and checks class names as you type.
- **Memory and first-start cost:** 3.5 to 3.8 GB for rust-analyzer on this workspace, and about 5 minutes on a cold cache before results are reliable.

What it does not lose: completion of elements, per-element attributes, events, components, props and every Rust expression inside the macro works, and the compiler checks the whole view as strictly as TypeScript checks TSX.

## Check 2: the "Korean bug" in the Dioxus and Xilem proofs

**Verdict: it is the font on the machine, made worse by one rule in Parley's font selection. With Droid Sans Fallback out of the way, Korean renders correctly in both proofs, with and without a final consonant. Nothing else is wrong with Korean.**

| Setup | Dioxus Native (Blitz, Parley 0.14) | Xilem (Masonry, Parley) |
|---|---|---|
| Machine fonts as installed (google-droid-sans-fonts present) | **Broken**: open syllables (하, 세, 요, 어, 가나다…) drawn as separate jamo; closed syllables correct, except those whose open part is 가 (각, 값) | **Broken**: 어 drawn as ㅇㅓ; 한, 국 correct |
| `FONTCONFIG_FILE` = system config plus `<rejectfont>` for `DroidSansFallback*` | **Correct**, all lines | **Correct** |
| Droid font directory hidden by `bwrap --tmpfs`, private fontconfig cache | **Correct**, all lines | **Correct** (but see the side note) |

Evidence: `results/korean-samples-compare.png` (Dioxus, three setups stacked: default, fcfile, hidden), `results/korean-samples-{default,fcfile,hidden}.png` (full screens), `results/korean-demo-*.png` (the unmodified demo's original sample line), `results/korean-xilem-compare.png` and `results/korean-xilem-*.png`.

The Dioxus run used the spike's demo, built from a scratch copy with three extra sample lines (`korean/add-samples.py`): open syllables only, closed syllables only, and ordinary words. The Xilem run used the proof's already-built `kit-demo` in the `rouge-de-kit` machine, in a private headless sway; nothing was built there.

**fontique honours `FONTCONFIG_FILE`.** fontique 0.14 (the version in both proofs) calls the system libfontconfig (`FcInitLoadConfig`, `FcFontSort`, `FcFontMatch`), so the standard environment variable works; no namespace trick is needed. The `bwrap` run confirms it independently.

**Why the font wins, and why only some syllables break** (read from the code, consistent with every sample on screen):

1. Droid Sans Fallback (`DroidSansFallbackFull.ttf`) covers 3 of the 11,172 Hangul syllables (가 and two others) but all 67 modern conjoining jamo (U+1100 to U+11C2). Its fontconfig rule prepends it to `sans-serif`, so in fontique's expansion of `sans-serif` it sits ahead of Noto Sans CJK KR.
2. Parley (`parley_engine` 0.14, `shape/cluster.rs`, `calculate_coverage`) accepts a font for a cluster if the font covers the character **or its canonical decomposition**, and stops at the first family with complete coverage. It does not prefer a later family that has the precomposed syllable.
3. Unicode's canonical decomposition is pairwise: an open syllable 하 decomposes to ᄒ + ᅡ; a closed syllable 한 decomposes to 하 + ᆫ (the open syllable plus the final), not to three jamo.
4. So for 하, Droid "covers" ᄒ + ᅡ and is chosen, and it draws the two jamo side by side. We did not inspect its tables to see why it does not compose them. For 한, Droid lacks 하, so it does not cover the decomposition, and Parley moves on to Noto Sans CJK KR, which draws it correctly. For 각, Droid has both 가 and ᆨ, so 각 breaks too. That is the exception visible in the closed line.

The earlier proofs' remark that "all the syllables are in Noto Sans CJK" was true but beside the point: for those clusters, Parley never reached Noto.

**What this means.** On our image, the fix is to not ship Droid Sans Fallback, or to reject it in fontconfig. Upstream, Parley could prefer a font that has the precomposed character over one that only covers its decomposition. That is worth reporting, but Korean works without it on a sane font set.

**Side note on the `bwrap` method.** Hiding the whole Droid directory also hides Droid Sans Devanagari and Droid Sans Thai. In the Xilem demo the Hindi and Thai line then rendered blank (no tofu either), so Xilem on this machine was using the Droid fonts for those scripts. The `FONTCONFIG_FILE` method rejects only the fallback font and is the precise test; both agree on Korean.

## Reproducing

Everything runs inside the OrbStack machine, from this folder. Scratch copies go in the machine's home folder, never in a tracked tree.

1. Export the spikes with `git archive`: `origin/spike/kit-dioxus` (`desktop/kit-spike-dioxus`), `origin/spike/style` (`desktop/style-spike`) and `origin/spike/kit-gtk` (`desktop/kit-spike-gtk`), each into its own scratch folder.
2. Add the style crates to the Dioxus workspace, as the style spike's `dev/sync.sh` does: copy `kit-style`, `tw`, `style-demo` and `style-min` into its `crates/` and add them to `members`.
3. Copy `lsp/builder_baseline.rs` into the gtk workspace as `crates/demo/src/builder.rs`, and add `mod builder;` to its `main.rs`.
4. `rustup component add --toolchain 1.100.1 rust-analyzer rust-src`.
5. `lsp/run-all.sh DIOXUS_WS GTK_WS` (about 70 minutes with a cold cache).
6. Formatting: build `dxfmt/` with `cargo build --offline --release`, then `RUSTUP_TOOLCHAIN=1.100.1 lsp/format-check.sh DIOXUS_WS/crates/demo/src/basics.rs DXFMT_BINARY results`.
7. Korean: `python3 -I korean/add-samples.py DIOXUS_WS/crates/demo/src/text.rs`, then build the demo and start the spike's `dev/session.sh`. Then `korean/shot.sh {default|fcfile|hidden} OUT.png -- DEMO_BINARY --renderer cpu --tab text`. For Xilem: `korean/xilem-shots.sh KIT_DEMO_BINARY results`.

What each results folder holds:
- `results/lsp/`: the full run with rust-analyzer's defaults: hover, definition, diagnostics with save, rename and format.
- `results/lsp-native/`: completion with editor-style filtering, and native diagnostics without saving.
- `results/lsp-native-experimental/`: the same native diagnostics with experimental diagnostics on.
- `results/lsp-builder*/`: the gtk4-rs baseline.

Home-folder paths in the raw responses are shortened to `~`.

## Verified, assumed, not done

**Verified by running:** every row in the tables above (three runs for each diagnostic), and the Korean screenshots for each font setup.

**Read from code, not run:**
- how fontique builds its fallback query;
- Parley's coverage rule;
- that `dxfmt` makes the same calls as `dx fmt`.

**Not done:**
- An interactive editor session: VS Code with rust-analyzer and the Dioxus extension. The extension is a desk check from its marketplace page.
- Finding why rust-analyzer's native type diagnostics stayed silent, even in plain Rust.
- The Xilem proof's own code under rust-analyzer. The builder baseline is gtk4-rs instead (see Setup).
- A Xilem rebuild with extra Korean samples. Its existing line (한국어) has one open syllable and two closed ones.
