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
- Plain `className="…"` strings and the `tw\`…\`` tag still compile, but in components and apps an element's look is a Tiwi component, and `className` is only for one adjustment at the call site of another module's component (D94, `kit/docs/component-style.md`).

## What a class means here

The rule: **a class we cannot draw exactly is a build error naming the class, file, line and
column**, never an approximation. A class that does nothing, alone and with the classes it is
compiled with, is an error too: a shadow colour with no shadow, or `from-50%` in one variant of a
component and the gradient in another. The two variants are compiled apart, so write what makes one
thing together in the base, in one variant, or part in the base and part in a variant.

Classes under different CSS variants do work together, as in CSS: `ring-2 ring-line-1
dark:ring-line-2` is a ring of 2 in dark too, and `bg-linear-to-b from-black to-white
dark:from-10%` moves the first stop in dark. This holds for a ring, a shadow, a gradient and an
offset. Two interaction states have no part of a style together, so
`ring-line-1 focus:ring-2 focus-visible:ring-line-2` is an error: write the whole ring under each.

Among the cases:

- Window units are window-relative (`w-screen`, `h-[calc(100vh-2rem)]`); `inset-x-0` keeps both
  edges; a `cubic-bezier` whose curve leaves 0..1 (an overshoot: `ease-overshoot`,
  `ease-[cubic-bezier(0.34,1.4,0.64,1)]`) plays exactly over its duration, for place, size,
  translation, scale, rotation and opacity, while colours take the same duration without
  overshoot; curves that settle inside 0..1 become springs of their duration with no bounce
  (a spring with bounce only from a `spring-*` class), and curves that end at speed (`ease-in`,
  `ease-linear`) are errors; multi-part shadows keep every part, inset
  shadows included; `focus-visible:` is shown focus, distinct from `focus:`; `focus-within:`,
  `peer-*:`, structural variants and `delay-*` are errors (an entrance has a delay of its own,
  `enter-delay-40`).
- Component states are variants: `open:`, `checked:`, `selected:`, `highlighted:`, `invalid:`,
  `disabled:` (and their `aria-*` forms).
  - Two written together mean both at once (T971): `open:selected:bg-raised` draws while the element
    is open and selected. The pair wins over what `open:` or `selected:` alone says of the same
    property, wherever each is written, in the base or in a variant of the component.
  - Between states the order is fixed, each over the ones before it: open, checked, selected,
    highlighted, invalid, disabled. So `highlighted:` wins over `open:selected:`, and
    `open:highlighted:` over `highlighted:`.
- Interaction states: `hover:`, `active:`, `focus:`,
  `focus-visible:`, `group-hover:`. The design gives controls no hover colour (D62); the classes
  exist for other surfaces. `group-active:` sets an element's background or border while an
  ancestor marked `group` is pressed, at once (a switch's thumb while its row or track is
  pressed, a checkbox's box while its row is pressed); other properties under it are errors.
  `adjacent-active:` sets an element's background or border while the element just before or
  just after this one, among its parent's children, is a group and is pressed (both sides,
  immediate neighbours only; the separator between two joined buttons); other properties under
  it are errors. `peer-*` stays an error; its message points here.
  `group-focus-visible:` draws an element's ring while the nearest ancestor marked `group` has
  focus from the keyboard (the row a list's keyboard is on); only the ring may be set under it.
- `corner-continuous` draws corners as continuous curves; `font-mono` turns ligatures off (the
  design's Commit Mono); `tabular-nums` gives digits of equal width (OpenType `tnum`, inherited);
  `whitespace-normal` wraps between words, and a word longer than its line between its
  characters (never inside one), as `line-clamp-*` does, so no `break-*` class is needed;
  `text-balance` on a wrapped text makes its lines about equally long; `text-pretty` fills the lines
  and keeps the last one from being a short word alone; `text-wrap` takes either back. Neither takes
  more lines than the text has without it. Balanced is for a title or a sentence: a text of more than
  six lines, a text that is cut and a monospaced one stay as they were. A balanced text with a
  `max-w-*` of its own is as wide as its longest line, and so is a box around it (`tooltipPanel.tsx`;
  T1602);
  `truncate` is one line, clipped, with an ellipsis (`truncate-fade` fades it instead and
  `truncate-middle` cuts its middle, below);
  `underline` underlines in the text's colour (at the font's own position: `underline-offset-*`,
  `decoration-*`, `overline` and `line-through` are errors) and `no-underline` turns it off. Inside a paragraph a text element
  is a run (`kit/docs/proposals/inline-text.md`): only the text classes apply there, and the core
  warns about the rest.
- A scrolling element's scroll bar (ours, `utilities.css`), as a scroll indicator inset:
  `scroll-bar-inset-t-*` and `scroll-bar-inset-b-*` leave room at the vertical bar's top and
  bottom, `scroll-bar-inset-s-*` and `scroll-bar-inset-e-*` at the
  horizontal bar's start and end, `scroll-bar-inset-y-*` and `-x-*` at both ends of one bar,
  `scroll-bar-inset-*` at all four; `scroll-bar-edge-*` moves the bars further in from the edges
  they run along. Spacing values or `[7.5px]`. The room is measured from the element's edge
  (T176). It is rarely needed: a scrolling element keeps its bar clear of its own rounded corners,
  of those of any box around it and of the window's, and follows its padding where something lies
  over that, with nothing written (T2336; `kit/docs/scrolling.md`, "Insets"). The thumb runs, is
  sized and shrinks past an end between the insets, and a click on the track still pages by the
  list's height. A written inset is never less than a corner's clearance;
  `scroll-bar-corners-none` turns the corners off, so only the insets written count.
- `bounce-always-y`, `bounce-always-x` and `bounce-always` (ours): a scrolling element whose
  content fits still stretches under a trackpad or touch drag and springs back, with the curve of
  an end, on that axis (UIKit's `alwaysBounceVertical`). A wheel notch does not bounce, no
  scroll bar shows, and such an element takes the drag rather than handing it to a scrolling
  element around it. On `<scroll>` and on the lists (List, Table and Sidebar take a
  `shouldBounce` prop for it). Off by default, except in Sidebar.
- **Scroll fade** (ours, `utilities.css`; T149): `scroll-fade` on `<scroll>` or a list makes its
  content fade to transparent toward each end along the scroll axis, in place of a hard edge.
  It is an alpha fade of the content (not a color laid over it), so it is right over a
  translucent material. The rule, the reference app's sidebar's (`kit_core::scroll_fade`, the
  tokens `--scroll-fade-*` in `design/theme.css`): at each end the full fade is 12% of the
  scroller's length, at most 40 points; resting at an end, the fade there is 4 points; scrolled
  away from that end, it grows to full over the first 96 points, linear in the offset through
  CSS's `ease-in-out`; the far end mirrors it. A scroller whose content fits shows the two 4
  point minimums. The backend evaluates it where the scroll offset lives, in the frame that
  draws the scroll (no React render, no message to the app), and nothing is computed while the
  content is still. A row brought into view (the keyboard moving a selection) stops clear of the
  full fade. The overlay scroll bar is not faded. Sizes, per element: `scroll-fade-N` or
  `scroll-fade-[40px]` the full fade's cap, `scroll-fade-[12%]` its share of the scroller's
  length, `scroll-fade-min-*` the fade at rest, `scroll-fade-reveal-*` the distance it grows
  over, `scroll-fade-inset-e-*` (and `-s-`) how far before the edge it ends, clear between (for
  something pinned over that end); with `-s-` or `-e-` (`scroll-fade-e-6`, `scroll-fade-min-s-0`)
  one end only, the start being the top, or a horizontal scroller's start (its right in
  right-to-left). Spacing values or `[24px]`. `scroll-fade-none` turns it off. The same
  properties may be set inline (`style={{ fade: true, fade_s: 24 }}`: `fade`, `fade_s`, `fade_e`,
  `fade_share`, `fade_min_s`, `fade_min_e`, `fade_reveal_s`, `fade_reveal_e`, `fade_inset_s`,
  `fade_inset_e`). Every Sidebar has the fade, with nothing to ask for (T539), and so has a List
  that is a sidebar (`isInSidebar`, T691). The fade follows the scroll axis; a scroller that scrolls both ways fades all four edges. Not built: the reference's
  second variant for opaque backgrounds, which paints the fade as the background's color over
  the content so that things pinned inside the scroller are not faded; it is the alternative if
  the mask proves expensive.
- **Fade truncation** (ours, `utilities.css`; T315): `truncate-fade` keeps a text to one line
  and, where it is cut, fades its last stretch to transparent in place of an ellipsis (a title
  or a band name in a narrow row). A text that fits is drawn whole, with no fade. The fade is at
  the end of the text's own direction, so a Hebrew or Arabic line fades at its left and keeps its
  first words whole; it is 1.5 times the text's size long, or `truncate-fade-N` (spacing values
  or `[24px]`). Like the scroll fade it is an alpha fade of the glyphs, so it is right over a
  translucent material, and it is worked out with the text's layout, not each frame. The text
  is not clipped down the page (descenders and accents keep their room), and the whole string
  stays the element's: the accessible name, copying and the inspect tree have all of it. Later
  wins between the modes: `truncate` or `text-ellipsis` after it brings back the ellipsis,
  `text-clip` turns both off. Inline: `truncate: "fade"` (beside `true` for the ellipsis and
  `false`), and `truncate_fade` for the length in points. With `line-clamp-*` the text wraps and
  keeps that many lines, and when more would follow, the last line it keeps fades out over its
  own last stretch (where that line ends, its left for a Hebrew or Arabic line) in place of the
  ellipsis; the lines past it are not drawn but stay the element's text. Not on a text field.
- **Middle truncation** (ours, `utilities.css`; T861): `truncate-middle` keeps a text to one line
  and, where it is cut, leaves out its middle for an ellipsis, so that both ends stay: "North
  coast surv…rev 2.pdf". It is for a file's name, whose end tells two revisions or two kinds
  apart. As many letters stay before the ellipsis as after it (one more before, when the count is
  odd); the cut falls between whole letters, never inside an emoji or an accented one, and the
  spaces beside the ellipsis go. With `line-clamp-2` (a name under a large icon) the last ten
  letters stay, and the first line is whole where the box has room for that. A text that fits is
  drawn whole. The whole string stays the element's: the accessible name, copying and the inspect tree
  have all of it. Later wins between the modes, as above. Inline: `truncate: "middle"`. Not on a text field. `CutTextTooltip`
  (packages/components) shows the whole of it when the pointer rests on it.
- **Edge fade** (ours, `utilities.css`; T315): on any element but a scroller (which has the scroll
  fade), `edge-fade-*` makes what it contains (a box's children, a text's glyphs) fade to
  transparent toward one or more of its sides, and clips it to its box at the others, as
  `overflow-hidden` does. `edge-fade-N` fades all four sides over N; `edge-fade-s-N`, `-e-`,
  `-t-`, `-b-` one side (start, end, top, bottom: the start and end mirror in right-to-left).
  `edge-fade-inset-<side>-N` ends that side's clip and fade N before the edge, clear between: room
  for something pinned over that edge. `edge-fade-band-<side>-<from>-N` limits that side's fade
  and inset to a band N long of the other axis, measured from its top or bottom (`t`, `b`) for
  the start and end sides and from its start or end (`s`, `e`) for the top and bottom ones;
  elsewhere along that side the element clips hard at its box. A notification's text fading
  under the controls on its last line: `edge-fade-e-6 edge-fade-inset-e-[60px]
  edge-fade-band-e-b-5`. Whether a piece of the content is within a band is decided once for
  the piece, by its centre, when the frame is built: a line of text, a row or an icon is in or
  out whole, so **a single box that straddles the band's edge fades whole or not at all** (a
  paragraph's lines are pieces; a box with a fill is one). Spacing values or `[24px]`;
  `edge-fade-none` turns it off. Like the scroll fade, it is an alpha fade of the content, right
  over a translucent material, computed when the frame is built, not by the app. Inline:
  `edge_fade` (true or false), `edge_fade_s`, `_e`, `_t`, `_b`, `edge_fade_inset_*`,
  `edge_fade_band_*` and `edge_fade_band_from_*` (`"t"`, `"b"`, `"s"` or `"e"`).
- Motion is opt-in. An element without a motion class appears whole in the frame it is added,
  is gone in the frame it is removed, and takes every change (size, place, colour, opacity,
  transform) at once; nothing fades or slides by default, whatever draws it (docs/protocol.md,
  "Motion"; D70). It moves only when its classes ask: `transition` and `transition-all` animate
  every change (with `duration-*` and `ease-*`), `spring-*` and `motion-*` set a spring, `enter-*` and
  `exit-*` play an entrance and an exit, `exit-children-*` says how the children a change
  removes leave (a counter's roll), `blur-fade-*` blurs whatever of these fades, `loop-*`
  repeats (all but the first two are ours, `utilities.css`). `loop-turn` turns once every 0.96 s, and fades in place where motion is reduced (the spinner's). Property-scoped transitions are errors.
- A spring wins over a `transition` beside it, whatever the order, at rest or under a variant
  (T614): nobody writes a spring to have it ignored. A `duration-*` or an `ease-*` beside a spring
  is an error, as it would do nothing; but on an element with `enter-*` or `exit-*`, a curve no
  spring draws (`ease-in`) and its duration time the entrance and the exit alone. Of a spring and
  `transition-none`, the later one wins.
- The standard entrance and exit have names (T1596, D229; [motion.md](../../docs/motion.md)):
  `enter-standard` and `exit-standard`, and `enter-standard-blur` and `exit-standard-blur` for the
  same with a blur by size. They are what an element that appears or leaves takes; the classes they
  are made of (`enter-scale`, `exit-scale`, `blur-fade`) are for a design of its own.
- A blur fade (ours, `utilities.css`; the owner, 2026-12-21: "It should blur fade and not just
  fade. That will be the case for many animations"): with `blur-fade`, every entrance and exit
  of the element that fades (`enter-*`, `exit-*`, and its `exit-children-*`, a roll included)
  also blurs, fully when the element is invisible and not at all when it is whole, on the
  opacity's curve and timing. Its radius (the Gaussian's standard deviation, in points):

  | Class | Radius |
  | --- | --- |
  | `blur-fade` | by size: an eighth of the element's smaller side, 2 to 12 points (a line of 13 pt digits 2, a 100 pt popover 12) |
  | `blur-fade-1`, `-2`, `-3`, `-4`, `-6`, `-8`, `-12` | that many points |
  | `blur-fade-none` | none: a plain fade (also turns off the blur of `enter-blur` and `exit-blur`) |

  `enter-blur` and `exit-blur` are a fade with a blur by size (`enter-fade blur-fade`), unless a
  `blur-fade-*` class gives another radius. The style property is `blur_fade`: `"auto"`, a
  number of points, or `"none"`. Reduced motion drops the blur and keeps the fade. The radius
  rule is a proposal for the owner to judge in the canvas (Foundations/Motion, "Blur fade").
  What it costs a frame while it plays (measured 2026-12-21, T283): on the GPU (the macOS test
  VM) nothing seen, for a line of digits or a 300 by 200 point panel at 12 points: the frames
  stay 16.3 ms apart, with 0.3 to 0.4 ms more of the frame's own work. On the software painter a
  line of digits costs about 0.1 ms (Linux) to 1 ms (macOS) more, but a 300 by 200 point panel
  costs 7 to 13 ms more (Linux) and 7 ms more on macOS, where its frames went from 25 to 33 ms
  apart: on a large surface without a GPU it is not free.
- 3D turns, one-axis scales and the transform origin are inline style properties for now, not
  classes: `style={{ rotateX: -6, perspective: 1200, transformOrigin: "top", scaleY: 0.95 }}`
  (also `rotateY` and `scaleX`; meanings, units and what moves on a spring in
  `docs/protocol.md`, "Transforms"). Tailwind's `rotate-x-*`, `rotate-y-*`, `perspective-*`,
  `origin-*`, `scale-x-*` and `scale-y-*` are not mapped to them yet; they would be added to both resolvers
  together when components need them (T146 proposed them).
- `@rouge-kit/style/theme.css` is the design's tokens (`kit/design/theme.css`), the one theme
  both resolvers read.

### Pointer shapes

`cursor-*` names the pointer's shape over an element and while a press on it is held, by CSS's
names: `default`, `none`, `context-menu`, `help`, `pointer`, `progress`, `wait`, `cell`,
`crosshair`, `text`, `vertical-text`, `alias`, `copy`, `move`, `not-allowed`, `grab`, `grabbing`,
`col-resize`, `row-resize`, `ew-resize`, `ns-resize`, `nesw-resize`, `nwse-resize`, `zoom-in`,
`zoom-out`. Any other name is an error that lists these. Inline, it is `style={{ cursor: "grab" }}`.
The design keeps the arrow on controls (no hand on buttons): this is for text, resizing, dragging
and the like, not for hover feedback.

It takes the conditions a class takes (`disabled:`, `checked:`, `dark:`, `md:` ...) and a change
shows at once under a resting pointer. `hover:`, `active:` and `focus:` do not take it, as they take
only what is painted without a rebuild.

An element that names none has the shape of the nearest one above it that names one. Three keep
their own unless they name another themselves: a text field and selectable text the I-beam, a link
in text the hand (in CSS the last two would take the ancestor's). A run inside a text takes none.
While the button is held on an element that takes the press, its shape stays wherever the pointer
goes.

What a system does not have:

| Kind | macOS | Rouge's desktop |
| --- | --- | --- |
| `context-menu` | its own | its own |
| `help`, `progress`, `wait` | the arrow (macOS offers them only privately, and we use no private interface) | its own |
| `move` | the open hand | its own |
| `cell` | the crosshair | its own |
| `nesw-resize`, `nwse-resize` | its own from macOS 15, the crosshair before | its own |
| `zoom-in`, `zoom-out` | their own from macOS 15, the arrow before | their own |
| `col-resize`, `row-resize` | their own | the arrows of `ew-resize` and `ns-resize` |

Another Wayland compositor shows its own theme's picture for each shape the app asks for. The
canvas entry "Foundations/Layout/Pointer shapes" has them all.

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

`yarn test`: the resolver and compiler tests, Tiwi's own tests ported to our elements, and the type
tests (including the wrong-variant errors).
