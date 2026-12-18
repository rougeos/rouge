# @rouge-kit/style

Styling for apps written against the framework: Tailwind classes, compiled when the app is built
into the core's style properties (`crates/core/src/style.rs`). Nothing parses a class at run time.
The Rust twin is the `tiwi!` macro (`crates/kit-macros`), which resolves the same classes the same
way through `crates/style-resolve`; `tests/style-conformance` checks that both give the same style.

## Styled components

The standard way to style is the form of Tiwi (a public library, MIT): a component declared once
with its classes and typed variants.

```tsx
import { tiwi } from "@rouge-kit/style";

const Card = tiwi.view`
  p-2 bg-surface-1 rounded-xl shadow-md shadow-neutral-200
  ${{
    isUrgent: "shadow-red-200",                       // a boolean variant: $isUrgent
    size: { small: "p-3 text-sm", large: "p-5 text-xl" }, // a group: $size="large"
    $defaultVariants: { size: "small" },
  }}
`;
const BigCard = tiwi(Card)`rounded-2xl ${{ size: { huge: "p-8" } }}`; // extension, any module

<Card $isUrgent $size="large" />
```

- Builders exist for our elements: `tiwi.view`, `tiwi.text`, `tiwi.input`, `tiwi.scroll`; `tiwi(C)`
  extends a styled component or wraps any component that takes `className`.
- Variants are typed: a wrong name or option is a TypeScript error. `$size={null}` turns a group off.
- Order is declaration order: the base, then each variant as declared (the later declaration wins
  when two set the same property), then a `className` passed by the caller.
- Every class string is compiled where it is written, in context: a base string with the classes
  before it (the extended component's and the earlier segments), a variant with all of the base.
  So `shadow-red-200` in a variant recolours the base's `shadow-md` (Tailwind ties shadows, rings
  and gradient stops to their colours through shared variables), and `left-4` in a variant places
  an element the base made `absolute`.
- Plain `className="…"` strings and the `tw\`…\`` tag still work for one-off styles.

## What a class means here

The rule: **a class we cannot draw exactly is a build error naming the class, file, line and
column**, never an approximation. A class that does nothing alone and nothing with its
component's other classes (a shadow colour with no shadow) is an error too. Among the cases:

- Window units are window-relative (`w-screen`, `h-[calc(100vh-2rem)]`); `inset-x-0` keeps both
  edges; an overshooting `cubic-bezier` becomes a spring with the matching bounce, and curves that
  end at speed (`ease-in`, `ease-linear`) are errors; multi-part shadows keep every part, inset
  shadows included; `focus-visible:` is shown focus, distinct from `focus:`; `focus-within:`,
  `peer-*:`, structural variants and `delay-*` are errors.
- Component states are variants: `open:`, `checked:`, `selected:`, `highlighted:`, `invalid:`,
  `disabled:` (and their `aria-*` forms). Interaction states: `hover:`, `active:`, `focus:`,
  `focus-visible:`, `group-hover:`. The design gives controls no hover colour (D62); the classes
  exist for other surfaces. `group-active:` sets an element's background or border while an
  ancestor marked `group` is pressed, at once (a switch's thumb while its row or track is
  pressed, a checkbox's box while its row is pressed); other properties under it are errors.
  `group-focus-visible:` draws an element's ring while the nearest ancestor marked `group` has
  focus from the keyboard (the row a list's keyboard is on); only the ring may be set under it.
- `corner-continuous` draws corners as continuous curves; `font-mono` turns ligatures off (the
  design's Fira Code); `tabular-nums` gives digits of equal width (OpenType `tnum`, inherited);
  `truncate` is one line, clipped, with an ellipsis.
- A scrolling element's scroll bar (ours, `utilities.css`), as a scroll indicator inset:
  `scroll-bar-inset-t-*` and `scroll-bar-inset-b-*` leave room at the vertical bar's top and
  bottom, `scroll-bar-inset-s-*` and `scroll-bar-inset-e-*` at the
  horizontal bar's start and end, `scroll-bar-inset-y-*` and `-x-*` at both ends of one bar,
  `scroll-bar-inset-*` at all four; `scroll-bar-edge-*` moves the bars further in from the edges
  they run along. Spacing values or `[7.5px]`. The room is beyond the bar's own gap (3 points):
  the thumb runs, is sized and shrinks past an end between the insets, and a click on the track
  still pages by the list's height. A scrolling element with rounded corners clears them
  without being told (at an end, the larger of its inset and the corner's clearance,
  `kit/docs/scrolling.md`); `scroll-bar-corners-none` turns that off, so only the insets
  written count. Corners drawn by a frame around it are not its own: set the inset for those.
- `bounce-always-y`, `bounce-always-x` and `bounce-always` (ours): a scrolling element whose
  content fits still stretches under a trackpad or touch drag and springs back, with the curve of
  an end, on that axis (UIKit's `alwaysBounceVertical`). A wheel notch does not bounce, no
  scroll bar shows, and such an element takes the drag rather than handing it to a scrolling
  element around it. On `<scroll>` and on the lists (List, Table and Sidebar take a `bounce`
  prop for it). Off by default.
- Motion is opt-in. An element without a motion class appears whole in the frame it is added,
  is gone in the frame it is removed, and takes every change (size, place, colour, opacity,
  transform) at once; nothing fades or slides by default, whatever draws it (docs/protocol.md,
  "Motion"; D70). It moves only when its classes ask: `transition` and `transition-all` animate
  every change (with `duration-*` and `ease-*`), `spring-*` sets a spring, `enter-*` and
  `exit-*` play an entrance and an exit, `loop-*` repeats (the last four are ours,
  `utilities.css`). Property-scoped transitions are errors.
- 3D turns, one-axis scales and the transform origin are inline style properties for now, not
  classes: `style={{ rotateX: -6, perspective: 1200, transformOrigin: "top", scaleY: 0.95 }}`
  (also `rotateY` and `scaleX`; meanings, units and what moves on a spring in
  `docs/protocol.md`, "Transforms"). Tailwind's `rotate-x-*`, `rotate-y-*`, `perspective-*`,
  `origin-*`, `scale-x-*` and `scale-y-*` are not mapped to them yet; they would be added to both resolvers
  together when components need them (T146 proposed them).
- `@rouge-kit/style/theme.css` is the design's tokens (`kit/design/theme.css`), the one theme
  both resolvers read.

## Building

- Vite: `styleCompiler({ css })` from `@rouge-kit/style/plugins`, with hot updates (an edit to a
  base component recompiles the modules that extend it, and styled components keep their React
  state across an edit).
- esbuild and Bun: `styleCompilerEsbuild`, `styleCompilerBun`.
- `css` is the app's Tailwind entry (default: Tailwind, our utilities and the design tokens).
  Source maps stay correct through the compilation.

## Editor setup

- **Completion and hovers**: the Tailwind CSS IntelliSense extension, with the settings in
  [`editor-settings.jsonc`](editor-settings.jsonc) copied into the workspace settings (set
  `configFile` to the app's CSS entry). It completes inside `tiwi` templates, variant strings,
  `tiwi(Base)` extensions and the strings of the Rust `tiwi!` macro.
- **Our checker**: the extension knows Tailwind, not what we can draw. `kit-style-lsp --stdio`
  (`src/lsp.mjs`) is a language server that reports what the build would: unknown and undrawable
  classes, at their position, as you type. Start it with `initializationOptions: { css:
  "src/app.css" }` (relative to the workspace root) from any editor's generic LSP client.
- `test/editor/check.py` drives both servers and rust-analyzer by script, as an editor would.

## Tiwi

Tiwi is vendored with one patch (making its class merge a parameter); see
[`vendor/README.md`](vendor/README.md) for what it changes, why a copy rather than the npm
package, and how to check the copy against upstream.

## Tests

`npm test`: the resolver and compiler tests, Tiwi's own tests ported to our elements, and the type
tests (including the wrong-variant errors).
