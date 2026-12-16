# Styled components with Tailwind classes, in TypeScript and Rust: a proof

Decision D57 asks for the styling experience of the Tiwi library (github.com/baqhub/tiwi, MIT,
npm `tiwi` 4.0.0): a component declared once with its Tailwind classes and typed variants, in
TypeScript and in Rust, with completion and checking inside the class strings. D52 accepts a Rust
macro only if the editor's completion and type checking work inside it. This proof builds both
sides on the React-on-Rune layer of spec 02 section 10.22 and on Rune's Rust interface, and checks
the editor story by script.

## Verdict

**Rust: yes, and it passes D52's bar, with one caveat.** A `styled!` macro declares components
with Tailwind strings and typed variants. Each component becomes a real struct, each variant group
an enum and each variant a method, so rust-analyzer completes, hovers, jumps to and type-checks
them while typing. An unknown or unsupported class is a compile error that names the class and is
shown while typing. **The caveat:** on stable Rust the error marks the whole string literal, not
the class inside it. The message gives the class and its character position. Marking the exact
class needs `proc_macro::Literal::subspan`, which is still unstable (E0658 on Rust 1.99 and 1.100).
Inside the class strings, the Tailwind language server completes and hovers as in TypeScript.
The macro produces a plain `Copy` style value in our own terms (`tw_style::Style`). It does no
parsing and no allocation when the app runs: the generated code is a sequence of field
assignments. A 210-line adapter is the only code that names Rune. A Rust resolver, checked
against the TypeScript one, gives the same style for every class the demo uses (238 of 238).
Rune's hot reload with the macro was **not measured** (see below).

**TypeScript: yes, fully.** `tiwi.view`, `tiwi.text`, `tiwi.input`, `tiwi.scroll` and `tiwi(Base)`
work on our layer with Tiwi's exact API and types, because they *are* Tiwi's code: a ten-line
change to Tiwi (the class merge becomes a parameter, and a `tiwi/core` entry exports the builder)
lets our entry supply its own merge. Classes are still compiled at build time and never parsed
when the app runs: the build step replaces each class string of a template with a token and
registers the compiled style object for it; the run-time merge is the layer's existing 1 KiB
property merge, which gives Tiwi's "later declaration wins" without a class-merging library.
Evidence:

- Tiwi's own tests, ported: **34 of 34 pass** through the build step, comparing the style each
  element receives with the same classes compiled in one string. Tiwi's type tests, ported: all
  expected errors fire, the rest is clean. Tiwi's own 54 tests still pass on the patched Tiwi.
- The Tasks and Basics screens rewritten in the styled form render **pixel-identical** to the
  inline-class originals in 7 states (light and dark, selection, toggled task, count changed),
  with **identical element trees**; the layer's functional checks pass on them.
- Hot reload of a template or a variant edit: **9 to 23 ms** from save to frame, state kept, in
  every run, the same as inline classes (10 to 25 ms in the same session).
- Editor: the Tailwind CSS language server, with Tiwi's documented settings, completes the full
  class list with colour and CSS details and hovers with the CSS in all three positions (base
  template, boolean variant string, grouped variant string), and in `tiwi(Base)` templates; our
  additions (`enter-*`, `exit-*`, `spring-*`, `loop-*`) are listed. What it cannot know, classes
  our renderer cannot draw, is reported while typing by **a small language server of ours** that
  runs the build step itself: about 1 ms per keystroke, at the exact class. TypeScript itself
  rejects `$size="huge"` with the list of allowed values.

The one real difference from Tiwi on the web, found and handled: Tailwind combines some classes
through CSS variables (`shadow-md` plus `shadow-red-200`; `ring-2` plus `ring-accent`; a gradient
and its stops). Compiled alone, a variant string `shadow-red-200` would set nothing. Each string
is therefore compiled in the context of the component's base classes; a class that still sets
nothing is a build warning. Classes that only *reset* (`h-auto`, `w-auto`) cannot undo a base
value by property merging: a known gap, listed below.

## What a developer writes

The same component, in both languages. TypeScript (as Tiwi's README writes it, with our
elements):

```tsx
import { tiwi } from "tiwi-rune";

const Card = tiwi.view`
  p-2 rounded-lg bg-neutral-100 hover:bg-white
  shadow-md shadow-neutral-200

  ${{
    isUrgent: "shadow-red-200",
    size: { small: "p-3 gap-2", large: "p-5 gap-4" },
    $defaultVariants: { size: "small" },
  }}
`;

const BigCard = tiwi(Card)`rounded-xl`;

<Card $isUrgent={urgent} $size="large" testID="card" onPress={open}>
  {children}
</Card>
```

Rust:

```rust
use tw_style::styled;

styled! {
    pub Card = view "
        p-2 rounded-lg bg-neutral-100 hover:bg-white
        shadow-md shadow-neutral-200
    " {
        is_urgent: "shadow-red-200",
        size: { small: "p-3 gap-2", large: "p-5 gap-4" },
        defaults: { size: small },
    }

    pub BigCard = Card "rounded-xl"
}

Card::new().is_urgent(urgent).size(CardSize::Large)   // `None` is Tiwi's `null`
    .el(dark)                                         // the Rune adapter: El with the style applied
    .key("card").on_press(open)
    .child(children)
```

| Tiwi (TypeScript) | `styled!` (Rust) |
| --- | --- |
| ``tiwi.view`…` `` | `Name = view "…"` (also `text`, `input`, `scroll`) |
| ``${{ isUrgent: "…" }}`` | `{ is_urgent: "…" }`, a `bool` method |
| ``${{ size: { small: "…" } }}`` | `size: { small: "…" }`, an enum `CardSize` and a method |
| `$defaultVariants` | `defaults: { size: small }` |
| `$size={null}` | `.size(None)` |
| ``tiwi(Card)`…` `` | `BigCard = Card "…" { … }`, also across modules |
| inline `className` last | a builder call after `.el(dark)` (`.fill(…)`), last |

A real use, the task row of the Rust demo (`rust/demo/styled.rs`), next to its original:

```rust
styled! {
    TaskRow = view "flex w-full h-[34px] px-2 gap-2.5 items-center rounded-lg bg-transparent hover:bg-hover" {
        selected: "bg-accent-row",
    }
    Check = view "size-4.5 rounded-[5px] bg-control-off" { done: "bg-accent" }
    TaskTitle = text "text-[13px] grow shrink truncate text-ink" { done: "text-ink-secondary" }
}

TaskRow::new().selected(selected).el(dark)
    .key(format!("task-{id}")).role("listitem").focusable(true).on_press(select)
    .child(check)
    .child(TaskTitle::new().done(task.done).text(dark, task.title.clone()))

// The builder chain it replaces:
row().key(..).role("listitem").focusable(true).w_full().h(34.0).px(8.0).gap(10.0).center_y()
    .radius(8.0).fill(if selected { accent.alpha(0.18) } else { Color::TRANSPARENT }).hover_fill(t.hover)
    .child(el().size(18.0, 18.0).radius(5.0).fill(if task.done { accent } else { t.control_off }) /* … */)
    .child(text(..).font(type_::BODY).grow(1.0).shrink().truncate()
        .color(if task.done { t.text_secondary } else { t.text }))
```

What `styled!` generates for `Card` (`results/rust-expanded-card.rs`, abridged):

```rust
pub enum CardSize { Small, Large }
pub struct Card { is_urgent: bool, size: Option<CardSize> }
impl Card {
    pub const fn new() -> Self { Self { is_urgent: false, size: Some(CardSize::Small) } }
    pub const fn is_urgent(mut self, on: bool) -> Self { … }
    pub fn size(mut self, v: impl Into<Option<CardSize>>) -> Self { … }
}
impl tw_style::Styled for Card {
    fn style(&self) -> Style {
        let mut s = Style::NONE;
        s.fill = Some(Col::Rgba(0xf5f5f5ff));
        s.hover.fill = Some(Col::Rgba(0xffffffff));
        s.shadow = Some((4.0, 6.0, Col::Rgba(0xe5e5e5ff)));
        if self.is_urgent { s.shadow = Some((4.0, 6.0, Col::Rgba(0xffc9c9ff))); }
        if self.size == Some(CardSize::Small) { s.pt = Some(12.0); … }
        …
        s
    }
}
```

### Before and after: the Button of the demo

Before (`app/src/ui.tsx` of the React layer, inline classes and `cn`):

```tsx
export function Button({ label, onPress, testID, variant = "plain", disabled, className }: ButtonProps) {
  return (
    <view testID={testID} role="button" aria-label={label} disabled={disabled}
      onPress={disabled ? undefined : onPress}
      className={cn(
        "flex items-center justify-center h-8 px-3 rounded-lg transition duration-150 active:scale-95 focus-visible:ring-2 ring-accent disabled:opacity-40",
        variant === "primary" && "bg-accent hover:bg-violet-600 text-white",
        variant === "plain" && "bg-surface hover:bg-raised border border-line text-ink",
        variant === "danger" && "bg-rose-500 hover:bg-rose-600 text-white",
        className,
      )}>
      <text className="text-sm font-medium">{label}</text>
    </view>
  );
}
```

After (`ts/app/src/styled/uiStyled.tsx`):

```tsx
const ButtonBox = tiwi.view`
  flex items-center justify-center h-8 px-3 rounded-lg
  transition duration-150 active:scale-95
  focus-visible:ring-2 ring-accent disabled:opacity-40

  ${{
    variant: {
      plain: "bg-surface hover:bg-raised border border-line text-ink",
      primary: "bg-accent hover:bg-violet-600 text-white",
      danger: "bg-rose-500 hover:bg-rose-600 text-white",
    },
    $defaultVariants: { variant: "plain" },
  }}
`;

const ButtonLabel = tiwi.text`text-sm font-medium`;

export function Button({ label, onPress, testID, variant, disabled, className }: ButtonProps) {
  return (
    <ButtonBox testID={testID} role="button" aria-label={label} disabled={disabled}
      onPress={disabled ? undefined : onPress} $variant={variant} className={className}>
      <ButtonLabel>{label}</ButtonLabel>
    </ButtonBox>
  );
}
```

What the build turns `ButtonBox` into (abridged; `dist/app-styled.mjs` unminified):

```js
__tiwiReg({
  "\0dac18b:0": { dir: "row", items: "center", justify: "center", h: 32, pl: 12, pr: 12, radius: 8,
                  motion: { d: 0.15, b: 0 }, press: { scale: 0.95 }, focus: { ring: [2, 0, "#6b5cf2ff"] },
                  disabled: { opacity: 0.4 } },
  "\0dac18b:1": { fill: { l: "#ffffffff", d: "#23242bff" }, bw: 1, bc: { l: "#e3e5eaff", d: "#353740ff" }, ... },
  "\0dac18b:2": { fill: "#6b5cf2ff", color: "#ffffffff", hover: { fill: "#7f22feff" } },
  ...
});
const ButtonBox = tiwi.view`\u0000dac18b:0${{
  variant: { plain: "\0dac18b:1", primary: "\0dac18b:2", danger: "\0dac18b:3" },
  $defaultVariants: { variant: "plain" },
}}`;
```

## Steps and evidence

| Step | Result | Evidence |
| --- | --- | --- |
| 1. Tiwi's API on our layer | `tiwi.view/text/input/scroll`, `tiwi(Base)`, boolean and grouped variants, `$defaultVariants`, `null`, the legacy `variants` prop, `VariantPropsOf`, inline `className` last. Tiwi's component code is used unchanged apart from the merge parameter. | `ts/packages/tiwi-rune/`; `vendor/tiwi-core-entry.patch` |
| 1. Build step | Each class string of a template becomes a token and a hoisted style object; unknown class = build error at the exact class (`file:line:col`); unsupported = warning with the reason; a class that sets nothing even in context = warning | `src/transform.mjs`, `src/plugins.mjs` (Vite and esbuild) |
| 1. Tiwi's tests ported | 34/34 pass through the build step; ported type tests clean, every expected error fires | `results/tests.txt`, `ts/packages/tiwi-rune/test/` |
| 1. Tiwi unchanged for the web | Tiwi's own suite on the patched Tiwi: 54/54; its `tsc` clean; its build emits `tiwi/core` | run in the machine (vitest 4.1.10, `vp pack`) |
| 2. Two screens rewritten | Tasks and Basics (and the shared Button, Card, Field) in the styled form, next to the originals | `ts/app/src/styled/` |
| 2. Same rendering | 7 states, inline against styled: 0 pixels different, element trees equal (light, count changed, tasks, selected, toggled, dark tasks, dark basics) | `results/compare-node.json`, `results/compare-*.png` |
| 2. Functional checks | The layer's `checks.py` on the styled screens: pointer toggle, 30 clicks (2.1 ms median click to frame), virtual list, scroll-linked header and drag with 0 React commits, an external write on screen in 16 ms | `results/checks-styled-node.json` |
| 2. Hot reload | Template edit 23/12/13 ms, variant edit in the screen 14/12/10 ms, variant edit in the shared file 14/9/15 ms, handler 12/19/18 ms; state kept in all 12 runs; host never restarted. Inline baseline in the same session: 25/18/14 ms (class), 25/14/10 ms (shared file) | `results/hmr-styled-node.json`, `results/hmr-inline-node.json` |
| 3. Tailwind language server over TypeScript | Completion (24,061 items, with CSS detail and the colour) and hover (the CSS) in base template, boolean variant, grouped variant and `tiwi(Base)` templates; nothing outside a class string; our additions listed; its only diagnostic is `cssConflict` | `results/tw-lsp-ts.json` |
| 3. Unsupported classes while typing | Our language server (`src/lsp.mjs`, 100 lines): unknown and unsupported classes at the exact class, 0.6 to 2.3 ms per change | `results/own-lsp-ts.json` |
| 3. Variant props checked by TypeScript | `$size="huge"`: `Type '"huge"' is not assignable to type '"large" \| "small" \| null \| undefined'.` | `results/type-errors.txt` |
| 4. Rust syntax | Three syntaxes weighed (below); `styled! { Name = view "…" { variants } }` chosen | `rust/tw-styled/` |
| 5. Macro and resolver | Proc macro (`tw-styled`, about 515 lines), style type (`tw-style`, 188), Rust resolver reading Tailwind's `theme.css`, our `rune.css` and the app's CSS (`tw-resolve`, about 1,035), Rune adapter (`tw-rune`, 210). Tiwi's rules ported as 7 tests: pass | `rust/`, `rust/tw-style/tests/styled.rs` |
| 5. Conformance | Demo classes and edge cases: 238/238 identical. All 38,993 classes Tailwind lists: see below | `results/rust-conformance.json`, `results/rust-conformance-wide.json` |
| 6. Rust demo rewrite | Task row, check box, title and the button in `styled!`, beside the builder chains; switched by `DEMO_STYLED=1` | `rust/demo/styled.rs`, `dev/rust-setup.sh` |
| 6. Same rendering | Basics, light and dark: trees equal, at most 1 colour step on 174 and 232 pixels. Tasks: one real difference, `truncate` (below) | `results/rust-render.json`, `results/rust-render/` |
| 6. Hot reload | Not measured | |
| 7. rust-analyzer | Completion, hover, go-to-definition and type errors on the generated items; class errors while typing, marking the whole string | `results/rust-editor.json`, `results/rust-editor-typing.json` |
| 7. Tailwind language server over Rust | Completion (19,321 items, with the app's tokens) and hover in every class string of the macro | `results/rust-editor.json` |

The machine was shared with another job's builds and benchmarks; load averages during the runs
are in each JSON file (1 to 10). Timings are indicative, not benchmarks.

## Editor support, TypeScript

The Tailwind CSS language server 0.16.0 (the engine of the Tailwind CSS IntelliSense extension)
was driven over the language-server protocol with the settings Tiwi's README gives
(`tailwindCSS.classFunctions: ["tiwi", "tiwi\\.[a-z-]+"]` and its `experimental.classRegex`
for `tiwi(Base)`, generics and `${{…}}` blocks), on a file in the styled form
(`ts/dev/tw_lsp_check.py`).

| Position | Completion | Item details | Hover | Diagnostics |
| --- | --- | --- | --- | --- |
| Base template ``tiwi.view`…` `` | 24,061 classes, 0.15 s first | `bg-red-500`: `background-color: oklch(63.7% 0.237 25.331);`, colour `#fb2c36` | CSS of the class (`.bg-surface { background-color: light-dark(#ffffff, #23242b) }`) | `cssConflict` only |
| Boolean variant string `isUrgent: "…"` | the same | the same | the same (`shadow-red-200`: its CSS variables) | the same |
| Grouped variant string `size: { small: "…" }` | the same | the same | the same (`text-sm`: size and line height) | the same |
| Extension ``tiwi(Card)`…` `` | the same (needs the `classRegex`) | the same | the same | the same |
| Outside a class string (control) | none | | | |
| Our additions (`rune.css`, `@utility`) | `enter-*`, `exit-*`, `spring*`, `loop-*` listed | | `.spring-bouncy { --rune-spring: 0.55 0.45 }` | |

What a developer sees, in order of strength:

1. **Completion and hover** as in any Tailwind project, inside every string of a styled
   component, once the two settings above are in the workspace (we would ship them in a project
   template). `editor.quickSuggestions.strings` must be on for completion while typing, as Tiwi's
   README says.
2. **Our additions** appear because the app's CSS entry imports `rune.css`, which declares them
   with `@utility`. Their hover shows our CSS variable, not a description; a `/* comment */` per
   utility would not show either (the server shows CSS only).
3. **Classes our renderer cannot draw.** The Tailwind server knows all of Tailwind and flags none
   of them: `z-10`, `space-x-2` and `bg-nope` pass silently. Our language server reports them while
   typing (`results/own-lsp-ts.json`):

   | Typed in a variant string | Diagnostic (at the class) | Time |
   | --- | --- | --- |
   | `z-10` | warning: `z-10: not supported: z-index: Rune paints in tree order` | 0.8 ms |
   | `bg-nope` | error: `bg-nope: Tailwind does not know this class` | 0.9 ms |
   | `ring-2` (no ring colour anywhere) | warning: `ring-2: has no effect here: …` | 1.3 ms |
   | `space-x-2` | warning: `space-x-2: not supported: it styles children or siblings …` | 2.3 ms |

   Options weighed: the Tailwind server's own lint settings (none covers unknown or unsupported
   classes); a TypeScript language-service plugin (not possible: TypeScript 7, the layer's
   compiler, is the native port and has no plugin interface); an oxlint or ESLint rule (works,
   but rules are synchronous and Tailwind's engine loads asynchronously, so it needs a worker
   bridge); **our own small language server** (chosen: it runs the build step itself, so editor and
   build cannot disagree, and any editor with LSP support can run it next to Tailwind's; VS Code
   needs a thin extension to start it, not written).
4. **Variant props** are checked by TypeScript with Tiwi's types: wrong value, wrong type, the
   unprefixed name (`size="small"`: "Did you mean '$size'?") and defaults that name no variant are
   all errors (`results/type-errors.txt`).

## Editor support, Rust

rust-analyzer 1.99.1 was driven over the language-server protocol on `rust/editor-probe/src/lib.rs`,
which is edited in memory only (`dev/rust_editor_check.py`, `dev/rust_ra_typing.py`). It was
ready in 20 s and used 693 MB on that small workspace.

| Position | Completion | Hover | Go to definition |
| --- | --- | --- | --- |
| `Card::new().` | `is_urgent`, `size`, `style()` (0.2 s) | signature and the generated doc | the variant's name in the macro |
| `CardSize::`, `BigCardSize::` | `Small, Large`; `Small, Large, Huge` | `Large = 1` | the option's name in the macro |
| An ordinary expression passed in, `.is_urgent(urg…)` | `urgent` | `let urgent: bool` | |
| `Card`, and `Card` as the base of `BigCard` | `Card` | the struct and its fields | `pub Card = …` |
| Names, keys and options inside the macro | none | field, method or enum value | |
| Inside a class string | none (that is the Tailwind server's) | none | |

A variant added inside the macro is completed at the use site before the file is saved (0.05 s).

| Mistake | Diagnostic | Where it points | When |
| --- | --- | --- | --- |
| Unknown class `bg-nope-500` | "`bg-nope-500`: unknown class (character 16 of the string)" | the whole string literal; an extension repeats it once on its own call | while typing (rust-analyzer's pulled diagnostics) and on `cargo check` |
| Unsupported class (`z-10`, `sm:`, `disabled:`) | names the class and the reason | the whole string | while typing |
| `CardSize::Huge` | E0599 | the name | while typing |
| `.is_urgent(3)` | E0308 | the argument | while typing |
| `defaults: { size: tiny }` | names the option | `tiny` | while typing |
| A text class on a `view` (`text-sm`) | names the internal property (`lhr`), not the class: to fix | the string | while typing |

Where the error points is decided by `proc_macro::Literal::subspan`: with it, a macro can mark a
range inside a string literal; without it (stable Rust), only the whole literal. The macro is
ready for it (it computes the class's character range); a nightly toolchain would mark the class.
When a class is wrong, the items are still generated, so the use sites keep completing.

**The Tailwind language server over the Rust file**, with `includeLanguages: { "rust": "html" }`
and the class regex `styled!\s*\{([\s\S]*?)\n\}` then `"([^"]*)"`: completion (19,321 items, the
app's `@theme` tokens included, e.g. `bg-card` with its `light-dark(…)` value and its colour) and
hover in the base string, a boolean variant string, a grouped variant string and an extension's
string. Its lint flags only conflicts. One caveat: an ordinary Rust string outside `styled!` also
got class completion; the container regex did not confine it, and the cause was not found. Our
`rune.css` additions were not checked on the Rust side (the probe's CSS does not import it).

**What an editor without the Tailwind extension gets:** everything in the rust-analyzer tables
(variant completion, types, class errors while typing), but no completion or hover inside the
class strings.

## Conformance between the two resolvers

The Rust resolver is a port of the TypeScript one, reading the same inputs (Tailwind 4's
`theme.css`, vendored with its MIT licence; our `rune.css`; the app's CSS). Both sides turn the same
class list into style JSON, and a script compares them (`dev/rust-conformance.sh`,
`dev/conformance-ts.mjs`, `dev/conformance-compare.py`).

- **The list** (`rust/conformance/classes.txt`: every class the demo uses, plus arbitrary values
  such as `w-[420px]`, opacity modifiers, `hover:`, `active:`, `focus:`, `dark:`, negative values
  and our additions): **238 of 238 identical**, including 5 that both reject.
- **Every class Tailwind lists** (38,993): 35,047 agree (27,635 of them because both reject the
  class). The rest:
  - 3,754 give an empty style in TypeScript (a build warning there) but are a compile error in Rust
    (`outline-*`, `text-shadow-*`, `will-change-*`): a policy difference to settle;
  - 164 are accepted only by TypeScript with a real effect (negative `-scale-*`, `-tracking-*`,
    `-bg-linear-*`; `scale-y`, `scale-z`, `translate-z`; `break-*`, `wrap-*`; `text-ellipsis`;
    `container`; `items-baseline-last`): Rust gaps;
  - 24 differ, all apparently TypeScript quirks (`bg-linear-*` alone gives an empty gradient;
    `blur-none`; `flex-initial` and `line-clamp-none` give `null`);
  - 4 are accepted only by Rust (`max-*-none`).

**One rendering difference found by the conformance of meaning, not of tables:** Tailwind's
`truncate` includes `overflow: hidden`, which both resolvers map to clipping; Rune's own
`.truncate()` does not clip. The styled task title therefore clips, and a descender of one Arabic
title loses about 32 pixels. The same holds on the TypeScript side. Which meaning we want is a
question for the owner.

## Hot reload

TypeScript: see the step table; a template or variant edit reloads like any other edit (9 to
23 ms, state kept).

Rust: **not measured.** Rune's hot reload needs a debug build of all of Rune under its `dx` tool.
There was none in the machine, and building one with two jobs beside another job's benchmarks was
not reasonable. Estimate only: an edit inside a class string changes only the body of `style()`,
the kind of edit the earlier Rune proof patched in about 1.1 s with state kept; adding or renaming
a variant changes a struct, which there meant a restart (9 to 13 s). Edits to the app's CSS file
are not watched by Rune's patcher.

## Design choices and alternatives

**Reuse Tiwi's code, with a new entry point, rather than a compatible library of ours.** Tiwi's
value is in its semantics (defaults, `null`, legacy variants, prop filtering, nesting) and its
types (about 300 lines of conditional types); both are subtle and both are tested. Our entry
supplies two things Tiwi already takes as a parameter or nearly: the element factory (our host
elements take the compiled style as `tw`) and the merge. The only change Tiwi needs is to make the
merge a parameter instead of importing `cn`, and to export the builder from a `tiwi/core` entry
(`ts/packages/tiwi-rune/vendor/tiwi-core-entry.patch`, 124 lines of diff, most of it the new entry
and package metadata; `vendor/make-patch.py` applies it). With it, Tiwi's own tests and build are
unchanged. Without it, a zero-patch route exists but is a hack: alias the `cn` package to our merge
in the bundler and wrap Tiwi's native entry. For the proof the patched files are vendored
(`vendor/tiwi/`, MIT, with the licence); no issue or pull request was opened. **Recommendation:**
offer Tiwi's maintainers the core-entry change (the owner's call), and ship our entry as a small
package of ours (`tiwi-rune` here, `packages/style` in spec 13) that depends on Tiwi; if the change
is not taken, keep the vendored copy, which is two files.

**Tokens instead of objects in the template.** Tiwi's template compiler keeps only string values
for variants. The build step therefore leaves the tagged template in place and replaces each class
string with a token (`"\0<module hash>:<n>"`) and registers the style objects at module scope. Tiwi's
code runs unchanged; the merge looks tokens up in a map; React's `memo` and the merged-object cache
keep the style object identical across renders (one of the ported tests checks it).

**Context rule.** Each class string is resolved together with the component's base classes, and
only the properties it sets alone or changes are kept. This makes `shadow-red-200`, `ring-*`
colours and gradient stops in variants behave as in Tiwi on the web, where the browser combines the
CSS variables. A base class of a component declared in another module is not visible to the build
step of this module (extension across modules); a variant that only modifies an imported base's
shadow or ring then sets nothing, and the build says so.

**Rust syntaxes weighed.**

| | Form | Verdict |
| --- | --- | --- |
| A (chosen) | `styled! { pub Card = view "p-2 …" { is_urgent: "…", size: { small: "…", large: "…" }, defaults: { size: small } } pub BigCard = Card "rounded-xl" }` | Closest to Tiwi: classes first, variants in a block, extension by naming the base; one macro declares many components |
| B | `#[styled(view, "p-2 …")] struct Card { #[variant("shadow-red-200")] is_urgent: bool, #[variant(small = "p-3", large = "p-5")] size: Option<CardSize> }` | More like ordinary Rust, but the developer writes the struct and the enum, and the classes are spread over attributes |
| C | `tw!("p-2 …")` returning a `Style`, variants as `if`s | Inline Tailwind, which the owner does not want; no variant items to complete |

**Rust, our own terms.** `styled!` produces a `tw_style::Style`: a `Copy` struct of `Option`s with
the same property set as the React host's style objects (colours are light and dark pairs). Later
declaration wins because later assignments overwrite earlier ones. Classes in variants are
resolved in the context of the base string, as in TypeScript. Extension works across modules: each
component also emits a hidden `macro_rules!` that an extension calls back into. Compile errors:
unknown or unsupported classes, text properties on a `view` (no text inheritance), breakpoints
(`sm:`; a style cannot see the window width), `disabled:` (use a variant), and a default naming no
option. `dark:` applies to colours only.

**Rust resolver: a port, not a generated table.** A table generated from the TypeScript transform
would make the two agree by construction, but arbitrary values (`w-[420px]`, `text-[13px]`) cannot
come from a fixed table. So the Rust side resolves classes itself, from the same CSS inputs, and the
conformance test keeps the two honest.

## What it takes to finish

| Piece | Size and time (one engineer) | Depends on Rune? |
| --- | --- | --- |
| TypeScript: `packages/style` (entry, build step, Vite and esbuild plugins), from this proof | 400 lines here; 1 week to production quality (source maps through the token rewrite, cross-module extension context, `h-auto`-style resets as explicit "unset" values, a `strict` mode) | No: produces our style objects; the merge is renderer-neutral |
| TypeScript: language server for unsupported classes, plus a VS Code extension that starts it and ships the Tailwind settings | 100 lines here; 3 to 4 days | No |
| Tiwi core entry upstream, or the vendored copy | A day either way | No |
| Rust: resolver gaps (164 classes), one shared conformance list in CI | about 1,035 lines here; 1 to 2 days | No |
| Rust: class-named errors for text properties; compile-fail tests (trybuild) | a day | No |
| Rust: rebuild when the app's CSS changes (works for cargo through `include_str`; rust-analyzer's cache untested) | half a day to check | No |
| Rust: ship `rune.css` so our additions complete; measure hot reload | a day | Hot reload: yes |
| Rust: breakpoints and `disabled:` | needs the core of spec 13 | Core |
| Rust: exact-class error position | free once `Literal::subspan` is stable, or now on nightly | No |
| Shared: one theme (design tokens) as the source for both resolvers, and the conformance list in CI | 2 to 3 days | No |

These are estimates.

**What depends on Rune and what does not.** The TypeScript side produces style objects in our own
terms (the layer's protocol, PROTOCOL.md of the React layer); only the host turns them into Rune
calls, so it carries over to another renderer, or to the core of spec 13, unchanged. On the Rust
side, `tw-style`, the macro and the resolver name nothing of Rune. Only `tw-rune` (210 lines: the
host's `apply` ported, plus `.el(dark)`, `.text(dark, s)`, `.input(dark, &edit)`, `.scroll(dark)`)
does.

**When the Rust interface is our own component model (spec 13 section 5).** `Style`, the
`Styled` trait, the macro and the resolver stay as they are. The adapter's `apply` moves into the
core's Rune backend. Components then return our own nodes carrying a `Style`, so `.el(dark)` and
its siblings go away (`Card::new().size(CardSize::Large)` becomes the node, or `.child(…)` takes
it), and the core picks the light or dark half of each colour, which also makes `dark:` beyond
colours, breakpoints and `disabled:` possible. Moving to another renderer means rewriting only
that backend.

## What I could not do

- No real editor session: completion, hover and diagnostics were checked over the protocol, as in
  spec 02 section 10.21. In VS Code the Tailwind extension's behaviour should match its server's.
- No Bun runs (the brief's tools for Bun exist; spec 13 settles on Node).
- Source maps of the styled step are generated, but whether a stack trace inside a styled
  component points at the right line after both build steps was not checked.
- Rune's hot reload with the macro (no debug build of Rune with `dx` in the machine; estimate
  above).
- The exact-class error position in Rust on stable (needs `Literal::subspan`); not tried on
  nightly in an editor.
- Confining the Tailwind server's completion to `styled!` in Rust files.
- Our additions in Rust-side completion (the probe's CSS does not import `rune.css`).

## Running it

Inside the Linux machine (paths relative to this folder):

```sh
dev/sync-ts.sh                       # copy of the React layer + this proof's files, in ~/tiwi-spike/rr
cd ~/tiwi-spike/rr
node dev/build-styled.mjs            # dist/app-styled.mjs (both versions of the two screens)
eval "$(SESS_STATE=~/tiwi-spike/sess-ts dev/session.sh start 1)"
python3 dev/compare.py node          # inline against styled: screenshots and trees
python3 dev/checks_styled.py node    # the layer's functional checks on the styled screens
python3 dev/hmr_styled.py node       # hot reload of template and variant edits
node dev/run-tests.mjs               # ported Tiwi tests (needs react-test-renderer 19.3.1) and type tests
python3 dev/tw_lsp_check.py <tailwindcss-language-server>
python3 dev/own_lsp_check.py
```

Rust (inside the machine; the workspace is `rust/`):

```sh
cargo test -p tw-style                # Tiwi's rules, ported
dev/rust-conformance.sh               # both resolvers on rust/conformance/classes.txt
dev/rust-setup.sh                     # copy of the Rune demo with the two hooks for rust/demo/
dev/rust-compare.sh                   # builder chain against styled!: renders and trees
python3 dev/rust_editor_check.py      # rust-analyzer and the Tailwind server on rust/editor-probe
```

## What is left in the machine

Everything is under `~/tiwi-spike` in the Linux machine, and none of its processes are running:
the copy of the React layer `rr` (with its `node_modules`, about 1 GB), the test dependencies
`testdeps`, the Tailwind language server `tools`, Tiwi's source and the patched copy `vendor`, and
`rust` (6.1 GB: a release build of the demo 5.8 GB, tool and rust-analyzer targets about 350 MB,
the demo copy, renders and logs). `rm -rf ~/tiwi-spike` removes it all.
