# React and Tailwind on Rune: a proof

A TypeScript layer that runs real React 19, styled with Tailwind classes that are compiled at
build time into Rune's own style properties, on the Rune UI framework (pinned at the revision the
earlier Rune proof used, `2276b3d`). Built on the owner's question: "Can you build a PoC of a
TypeScript layer for that that would use actual React + Tailwind?", and "Could we hook into the
compiler in Vite or something so that we transform the tailwind classes into the functions you
have with the styling inline instead?"

## Verdict

**Yes, it works, and it is good.** Unmodified React (`react` 19.3 and `react-reconciler` 0.34:
components, hooks, local state, context, keys, `memo`, Fast Refresh) drives a retained tree in
a Rust host built on Rune's public API, through a compact patch protocol in one process. Tailwind
v4's own engine resolves every `className` at build time; a table maps the CSS onto Rune's
properties; the bundle contains constant style objects and a 1 KiB merge function, with no CSS
engine and no class parsing at run time. An unknown class is a build error with file, line and
column; a class Rune cannot draw is a warning that says why.

What it is like in numbers (Node 26, CPU painter, details below):

- **A click reaches the screen in 3.4 to 3.6 ms** (median of 30, real pointer through the
  compositor, 7 ms worst), against about 90 ms for the first TypeScript prototype on Rune.
- **A one-row change in 1,000 rows sends one op of 54 bytes**, re-renders one React component and
  costs 19 ms of CPU on Node, three quarters of it Rune laying out and repainting; React's commit
  is 0.2 ms and the bridge 0.07 ms. On Bun the JavaScript side is about five times slower (38 ms
  in all).
- **Hot reload takes 11 to 27 ms from save to frame** and keeps state, without restarting the
  host (the earlier React proof: 153 ms median).
- **Animation never waits for JavaScript**: frames continue at the same rate while the script is
  blocked for 2 s; springs, loops, the scroll-linked header and the drag spring run in Rust with
  zero events to JavaScript. Switching to dark re-renders nothing in React.
- **200 characters typed as fast as the virtual keyboard goes into a controlled field: none lost,
  none reordered,** and React's state matches.
- **The weak points are memory and start-up.** One app is 92 to 101 MB with one malloc arena
  (141 MB with glibc's defaults) and each further app about 30 MB, against 52 MB and 9 to 14 MB
  for pure-Rust Rune: the JavaScript runtime and its second isolate are the difference. Start-up
  takes 131 to 163 ms of CPU to React's first frame, against 25 ms for pure Rune and 76 to 85 ms
  for React on Blitz. Rune itself was not modified.

The layer is about 4,900 lines, written in this session. It is a proof: it covers the demo, not
the whole of Rune or of Tailwind (see the coverage table and "Bugs and gaps").

## Milestones

| # | Milestone | Status | Evidence |
| --- | --- | --- | --- |
| 1 | Rust host: retained tree, patches, memo, Node-API addon, Rune on the main thread, events back | Done | `host/`, `packages/rune-react/PROTOCOL.md`; one process on Node and on Bun; frames continue during a 2 s JS block (`results/bench-*.json`, `js_block`) |
| 2 | React reconciler emitting patches per commit; intrinsic elements with types; a11y props; controlled inputs | Done | `packages/rune-react/src/reconciler.ts`, `elements.ts`; `tsc` clean; tree keys are the `testID`s (`results/checks-*.json`); 200 fast characters, 0 lost |
| 3 | Tailwind at build time: Vite, esbuild and Bun plugins; diagnostics; variants; dark and tokens in Rust; motion utilities; coverage | Done (coverage partial by design) | `packages/tailwind-rune/`; `results/compiled-Tasks.tsx.txt`; `results/tailwind-coverage.json`; theme switch with 0 React commits |
| 4 | Hot reload through Vite with React Fast Refresh, host not restarted | Done | `dev/dev-worker.mjs`, `results/hmr-node.json`, `results/hmr-bun.json` |
| 5 | `useLiveQuery` on SQLite in the JS process; one write path; rows by identity; writes from another process | Done | `packages/live-query/`; a write by another process reaches the tree in 12 ms (Node) and 32 ms (Bun) (`results/checks-*.json`) |
| 6 | Demo app: basics, SQLite tasks, 10,000 rows, text, motion | Done except `<image>` | `app/src/`, screenshots `results/screen-*.png` |
| 7a | UI-thread bindings: a scroll-linked effect and a drag-driven spring, in Rust, no JS | Done | `bind`, `drag`, `scrollValue` props; 0 React commits and 0 events during scroll and drag (`results/checks-*.json`) |
| 7b | Per-frame cost of a function in an embedded interpreter | Not done | time; sketch in "Code on the UI thread" |
| – | Measurements | Done | `results/bench-{node,bun}-{cpu,shipped}.json`, tables below |
| – | React Compiler | Not run | not a one-line change here (see "React versus signals") |

## How it is built

```
 process (node or bun)
 ├─ main thread ── dev/launch.mjs ── addon.run() ── Rune's event loop, the retained tree, view, paint
 │                                     ▲ apply(batch)          │ events (press, input, range, presented ...)
 │                                     │ request(json)          ▼ thread-safe function
 └─ worker thread ── the app: React + react-reconciler host config, live queries on SQLite
```

- **One process, two threads.** Rune builds its event loop on the main thread, as macOS requires
  of every window, and its `run` never returns while the window is open. So the launcher loads
  the addon and calls `run` on the main thread, and the app runs in a `worker_threads` worker
  with its own event loop. This is already the macOS shape; nothing in it is Linux-specific. The
  cost is a second JavaScript isolate (the launcher's, which only waits).
- **The addon** (`host/`, napi-rs, 1,200 lines of Rust) keeps a flat tree of nodes keyed by id,
  applies batches of ops, and builds Rune elements from it in Rune's `view`. Each node carries a
  version that changes when it or a descendant changes; an unchanged subtree is reused through
  `rune::memo::memo_with_hash`, keyed by the node's stable key (its `testID` or `n<id>`). Batches
  are parsed on the JavaScript thread and handed to the main thread with `AppHandle::update_if`.
- **The protocol** is in `packages/rune-react/PROTOCOL.md`: four calls (`run`, `connect`, `apply`,
  `request`), nine ops (create, patch props, set text, set input value, insert or move, remove,
  focus, blur, scroll to) and eleven events. The React host config is one client of it; a Preact or
  signals renderer can target the same ops.
- **The runtime seam** is `packages/rune-react/src/platform.ts`, the only module that knows whether
  it runs on Node or Bun. What a third runtime must provide is listed there and below.

### Intrinsic elements

`<view>`, `<text>`, `<input>`, `<scroll>` and `<vlist>` (used through the `<VirtualList>`
component). The names are React Native's vocabulary in lower case: they say what Rune draws (a
box, a run of text, a field, a scroll area), they do not pretend to be HTML (no `<div>` that
lacks half of what a `div` does), and lower case keeps them intrinsic for JSX. `<image>` was
planned and is not built.

Props for agents and accessibility: `testID` (or `id`) becomes Rune's key and test id, so the
accessibility tree and the inspect socket show `tab-tasks`, `task-3`, `check-3`; `role`,
`aria-label`, `aria-checked`, `disabled`, `focusable` map onto Rune's role, label, checked state,
disabled and focus. Without a `testID` a node's key is `n<id>`, stable for the node's life.

### Controlled inputs without the cross-thread problem

The classic failure: the user types "ab" quickly; React renders `value="a"` after the first key
while the field already holds "ab", and writing "a" back eats the "b". Here Rune owns the text,
the caret and the input-method composition. Each edit bumps a sequence number that travels with
the `input` event; when React sends a value back it includes the number of the last edit it had
seen, and the host drops a value older than the field's latest edit. A controlled field whose
app rejected an edit (the value did not follow) is reset to the app's value after the commit, as
React DOM does. Result: 200 characters typed with no delay, none lost or reordered, on both
runtimes.

### The virtual list

`<VirtualList items rowHeight renderRow>` renders a `<vlist count estimate>`; the host turns it
into Rune's `virtual_rows` inside a scroll area. Rows are requested across the boundary by range:
the host watches the scroll offset and sends `range {first, last}` when the visible rows change;
the component keeps a window (visible rows plus 20 above and below) and re-renders only when the
visible range leaves the inner margin. Rows JavaScript has not sent yet are drawn as empty
placeholders of the estimated height. Scrolling 60 wheel steps in the 10,000-row list caused 2
React commits; a fast fling landed on rows 321 to 385 with all rows filled.

## What a component looks like

The task row, as an outside developer writes it (`app/src/Tasks.tsx`):

```tsx
const TaskRow = memo(function TaskRow({ task, selected, onSelect }: Props) {
  return (
    <view testID={`task-${task.id}`} role="listitem" aria-label={task.title} layout
      onPress={() => onSelect(task.id)}
      className={cn("flex items-center gap-2.5 h-9 px-2 rounded-lg enter-slide-up exit-fade",
                    selected ? "bg-accent-soft" : "hover:bg-raised")}>
      <view testID={`check-${task.id}`} role="checkbox" aria-label={`Done: ${task.title}`}
        aria-checked={!!task.done} onPress={() => toggleTask(task)}
        className={cn("flex items-center justify-center size-4.5 rounded-md border transition duration-200",
                      task.done ? "bg-accent border-accent" : "border-line bg-surface")}>
        {task.done ? <text className="text-[11px] font-bold text-white">✓</text> : null}
      </view>
      <text className={cn("text-sm grow truncate", task.done ? "text-muted" : "text-ink")}>{task.title}</text>
    </view>
  );
});
```

What `tailwind-rune` emits for it (excerpt of `results/compiled-Tasks.tsx.txt`; the constants are
hoisted to module scope, so nothing is resolved per render, and `__twm` merges by object identity
with a cache, so the same combination is the same object and React's prop diff sends nothing):

```js
import { twm as __twm } from "tailwind-rune/runtime";
const __tw0 = {"dir":"row","items":"center","gap":10,"h":36,"pl":8,"pr":8,"radius":8,"enter":"slide-up","exit":"fade"};
const __tw1 = {"fill":{"l":"#e6e2ffff","d":"#3a3366ff"}};          // bg-accent-soft: light-dark() token, resolved in Rust
const __tw2 = {"hover":{"fill":{"l":"#eef0f4ff","d":"#2c2e36ff"}}}; // hover: painted by Rune, no view run
const __tw3 = {"dir":"row","items":"center","justify":"center","w":18,"h":18,"radius":6,"bw":1,"motion":{"d":0.2,"b":0}};
const __tw4 = {"fill":"#6b5cf2ff","bc":"#6b5cf2ff"};
const __tw5 = {"bc":{"l":"#e3e5eaff","d":"#353740ff"},"fill":{"l":"#ffffffff","d":"#23242bff"}};
const __tw6 = {"size":11,"weight":700,"color":"#ffffffff"};
const __tw7 = {"size":14,"lhr":1.429,"grow":1,"clip":true,"truncate":true};
const __tw8 = {"color":{"l":"#6b6f7bff","d":"#9a9eabff"}};
const __tw9 = {"color":{"l":"#1c1d22ff","d":"#f2f3f5ff"}};
// ...
<view testID={`task-${task.id}`} role="listitem" aria-label={task.title} layout
  onPress={() => onSelect(task.id)} tw={__twm(__tw0, (selected ? __tw1 : __tw2))}>
  <view ... tw={__twm(__tw3, (task.done ? __tw4 : __tw5))}>
    {task.done ? <text tw={__tw6}>✓</text> : null}
  </view>
  <text tw={__twm(__tw7, (task.done ? __tw8 : __tw9))}>{task.title}</text>
</view>
```

The same row in pure-Rust Rune (from the Rune proof, `desktop/kit-spike-rune/app/demo/src/tasks.rs`
on branch `spike/kit-rune`):

```rust
fn task_row(task: &Rc<Task>, selected: bool, t: Theme, dark: bool) -> El {
    let id = task.id;
    let task = task.clone();
    memo(format!("task-{id}"), (rc_ptr(&task), selected, dark), move || {
        let accent = tok::accent(0, dark);
        let check = el().key(format!("check-{id}")).role("checkbox").label(format!("Done: {}", task.title))
            .checked(task.done).focusable(true).size(18.0, 18.0).radius(5.0)
            .fill(if task.done { accent } else { t.control_off })
            .on_press(move |s: &mut State| { /* write, then s.sync() */ });
        row().key(format!("task-{id}")).role("listitem").focusable(true).w_full().h(34.0).px(8.0).gap(10.0).center_y()
            .radius(8.0).fill(if selected { accent.alpha(0.18) } else { Color::TRANSPARENT }).hover_fill(t.hover)
            .on_press(move |s: &mut State| { /* select, then s.sync() */ })
            .child(check)
            .child(text(task.title.clone()).font(type_::BODY).grow(1.0).shrink().truncate()
                .color(if task.done { t.text_secondary } else { t.text }))
    })
}
```

The two are close: Tailwind classes compile to the same builder calls (`row()`, `.gap(10)`,
`.radius(8)`, `.hover_fill(..)`), and `memo` plus row identity from the live query does what
Rune's `memo` with `rc_ptr` does.

## Tailwind at build time

### Method

`packages/tailwind-rune/src/resolve.mjs` loads Tailwind v4's design system from the app's CSS
(`app/src/app.css`: `@import "tailwindcss/theme" theme(inline)`, the utilities, our `rune.css`,
and the app's `@theme` tokens) and asks it for the CSS of each class (`candidatesToCss`). So the
theme, the spacing and colour scales, arbitrary values (`w-[420px]`, `bg-[#f25966]`,
`text-[11px]`), opacity modifiers (`bg-red-500/50`) and the app's own tokens all come from
Tailwind itself. A table of about 130 CSS properties then maps the declarations onto Rune's
properties: lengths in rem, px, % and `calc()`; colours in `oklch`, `color-mix` (Tailwind's
opacity modifier), hex, rgb and `light-dark()`; Tailwind's cross-class variables (gradient stops,
ring and shadow colours) are combined per variant group, as CSS would.

**Compared with parsing class names directly:** a parser of our own would need to re-implement
Tailwind's scales, theme, arbitrary values, modifiers, negative values and fraction syntax, and
follow every Tailwind release; it would disagree with the editor extension, which uses
Tailwind's engine. Tailwind's engine gives all of that for free and the mapping table only has to
know CSS, which changes slowly. The cost: about 30 ms to load the design system once per build,
and a few classes whose CSS is a selector rather than declarations (`space-x-*`, `divide-*`,
which style children) need special handling, which we have not written. Using the engine is
clearly better.

### The transform

`transform.mjs` parses each TSX file with `oxc-parser` and rewrites it with `magic-string`
(source maps kept). The same function backs the Vite plugin (dev and hot reload), the esbuild
plugin (production bundle) and a Bun plugin (`plugins.mjs`).

- A static `className="..."` becomes a module-level constant.
- `cn(...)`, `clsx(...)`, `classNames(...)`, ternaries, `&&`, template literals and object
  arguments (`cn({"bg-red-500": on})`) compile each string literal separately and merge at run
  time with `__twm`.
- On a host element the result becomes the `tw` prop; on a component it stays `className`, as a
  compiled value, so `className` props pass through components (`Button`, `Card`) and are merged
  at the host element.
- A class Tailwind does not know is an **error**: `Row.tsx:9:24: error: px-: Tailwind does not
  know this class`. A class Rune cannot express is a **warning** naming the class and the reason:
  `z-10: not supported: z-index: Rune paints in tree order`; `space-x-2: it styles children or
  siblings`; `peer-checked:...: peer-* variants need sibling state Rune does not expose`. With
  `strict: true` warnings fail the build.
- A string only known at run time (`CHIP[n - 1]`, a class built from pieces) gets a warning with
  file and line, and is looked up at run time in a table of every class that appears in a string
  literal of the module (Tailwind's own content-scanning rule), registered with `__twreg`. A class
  that is in no compiled module has no effect and is reported once at run time in development.

### Variants

| Variant | What happens |
| --- | --- |
| `hover:`, `active:` | Paint-only changes Rune draws without running the view: hover fill, border, scale; press fill, border, scale, colour, offset. Anything else under these variants is a warning. |
| `focus:`, `focus-visible:` | Focus fill, border and ring. `focus-within:` is treated as `focus:` (partly). |
| `disabled:` | Resolved in Rust from the `disabled` prop. |
| `dark:` and `light-dark()` tokens | Resolved in Rust from the system appearance. Switching appearance ran **0 React commits** and one Rust view run (0.44 ms). |
| `sm:` to `2xl:` | Resolved in Rust from the window width, so resizing needs no JavaScript; the memo key includes the breakpoint. |
| `group-hover:` | Partly: `group` (or our `hover-group`) on an ancestor becomes Rune's hover group; only paint changes. Other `group-*` are warnings. |
| `peer-*` | Not supported (warning): Rune does not expose sibling state. |
| `first:`, `odd:`, `before:`, `placeholder:`, `motion-safe:` ... | Warnings that say why (use the index in JavaScript; pseudo-elements; Rune applies reduced motion itself). |

### Motion

- `transition`, `duration-*`, `ease-*`: become Rune's `motion` spring with the same duration and
  no bounce (Rune animates with springs; `ease-out` matches closely, `ease-in` and `linear`
  differ in shape and say so as an info note). `transition-delay` is not supported.
- Transforms: `translate-x/y-*` (points), `scale-*`, `rotate-*` map; percentage translations,
  `transform-origin`, perspective and 3D do not.
- `animate-spin`, `animate-pulse`, `animate-ping`, `animate-bounce` become Rune's renderer-owned
  loops (spin exactly, the others approximated).
- Our utilities (`packages/tailwind-rune/rune.css`, declared with `@utility` so the editor
  extension completes them): `spring`, `spring-smooth`, `spring-snappy`, `spring-bouncy`,
  `spring-slow`; `enter-fade|scale|slide-up|slide-down|slide-left|push|blur` and the same `exit-*`;
  `loop-drift`, `loop-sway`; `hover-group`. Props for what is not a style: `layout` (layout
  animation on reorder), `matched="id"` (shared-element transition), `spring={[d, b]}`.
- `backdrop-blur-*` and `blur-*` map onto Rune's backdrop blur and blur.

### Coverage

Every class in Tailwind's class list (the list the editor extension completes; about 23,700 classes),
resolved alone. "Full" maps with no loss, "partly" maps with a documented approximation, "not"
gives a warning. The class counts are dominated by the colour scale (each colour utility has 300
classes), so the property columns count each CSS property once. Raw data:
`results/tailwind-coverage.json`.

| Family (Tailwind docs) | Classes | Full | Partly | Not | Properties full / partly / not | What is missing, and why |
| --- | --- | --- | --- | --- | --- | --- |
| Layout | 1,534 | 519 | 9 | 1,006 | 2 / 15 / 13 | `right`/`bottom` and fractional insets (Rune places absolute children from the top-left; `absolute_frac` exists, not mapped), `z-index` (Rune paints in tree order), columns, floats, `object-*` (no image element) |
| Flexbox and grid | 513 | 76 | 71 | 366 | 3 / 8 / 19 | Grid (Rune has `grid_columns`; not mapped), `order`, `flex-basis`, `place-*`, `justify-items`; row and column gaps share one gap |
| Spacing | 1,238 | 1,155 | 0 | 83 | 11 / 11 / 0 | `m-auto` (no auto margins in Rune's builders); `space-x/y` style children (counted under other) |
| Sizing | 1,015 | 705 | 0 | 310 | 0 / 12 / 0 | Viewport units other than 100%, `lh` units; min/max sizes in percent |
| Typography | 857 | 387 | 6 | 464 | 7 / 5 / 18 | Text decoration, `uppercase` and other transforms, numeric variants, indent, `text-shadow`, font families other than sans and mono |
| Backgrounds and gradients | 1,363 | 1,290 | 0 | 73 | 7 / 2 / 7 | Background images, size, position, blend; radial and conic gradients (Rune has them; not mapped) |
| Borders and radius | 5,147 | 1,063 | 315 | 3,769 | 13 / 5 / 23 | Per-side border widths and colours (Rune has `border_sides`; not mapped), dashed styles, `divide-*`, inset rings; outlines approximated by ring |
| Effects and shadows | 7,429 | 343 | 3 | 7,083 | 2 / 1 / 15 | Masks (6,400 classes), inset shadows, `mix-blend-*`; one outer shadow per element |
| Filters | 433 | 17 | 0 | 416 | 0 / 2 / 1 | Only `blur` and `backdrop-blur`; brightness, contrast, drop-shadow and the rest are not mapped |
| Transitions and animation | 36 | 23 | 5 | 8 | 5 / 2 / 1 | `delay-*`; easing curves become springs |
| Transforms | 680 | 347 | 42 | 291 | 0 / 4 / 6 | Percentage translations, origin, perspective, 3D, non-uniform scale |
| Interactivity | 2,432 | 6 | 36 | 2,390 | 2 / 1 / 36 | `accent-*`, `caret-*` and `scroll-*` (2,300 classes), `cursor-*` (Rune sets the cursor by role), `pointer-events`, `resize`, snap |
| SVG | 604 | 0 | 0 | 604 | 0 / 0 / 3 | No SVG element |
| Accessibility | 2 | 0 | 0 | 2 | 0 / 0 / 1 | `forced-color-adjust`; `sr-only` is not mapped (it should become "in the accessibility tree, not drawn") |
| Other | 411 | 4 | 0 | 407 | 1 / 0 / 11 | Selectors that style children (`space-*`, `divide-*`), tables, containers, overscroll |
| Ours (`rune.css`) | 21 | 21 | 0 | 0 | 5 / 0 / 0 | |

Reading it: the utilities an app's layout and look are built from (flex layout, spacing, sizing
in points, colours, radius, borders, one shadow, opacity, type size, weight and leading, springs,
enter and exit, hover and press) map fully. What does not map is either something Rune does not
draw (masks, blend modes, filters other than blur, SVG), something CSS does with selectors
(`space-*`, `divide-*`, `peer-*`), or something Rune has and we did not map yet (grid, per-side
borders, radial gradients, fractional insets): the last group is a few hours of table work each.

### The editor story (desk check)

- **TypeScript**: `className?: string` on every intrinsic element and component; `tsc` is clean on
  the demo. Our props (`layout`, `matched`, `bind`, `drag`, `spring`) are typed in
  `packages/rune-react/src/elements.ts`.
- **Tailwind IntelliSense** (desk check, not run in an editor): the extension finds a v4 project by
  its CSS entry (`app/src/app.css`, which imports `tailwindcss`) and completes in `className`
  attributes by default, and in `cn(...)`/`clsx(...)` calls once they are listed in its
  `tailwindCSS.classFunctions` setting (to be checked in an editor); our utilities are
  declared with `@utility`, which the extension reads, so `spring-bouncy` and `enter-fade`
  complete too. Hover previews would show CSS, not Rune properties. Its diagnostics know nothing of
  what Rune cannot draw; our build warnings fill that gap.

## Measurements

Method: `dev/bench.py` (parameterised by runtime, bundle and painter; `dev/bench.sh` runs the
matrix), after `desktop/bench`: the production bundle, a headless sway session at scale 1, PSS
from `/proc/*/smaps_rollup`, CPU per thread from `/proc/*/task/*/schedstat`, React and bridge
counters from the app's probe socket (`app/src/probe.ts`), Rune's counters from the host. "As
shipped" is Rune's default (CPU painter first, a software GPU device loaded in the background on
this machine with no GPU); "CPU painter" is `RUNE_CPU_FIRST=only`. OrbStack machine on an Apple
Silicon Mac that was busy with other work; load averages are given; minimum and median of
several runs. Raw data: `results/bench-*.json`.

### The matrix (default malloc settings)

| | Node, CPU painter | Node, as shipped | Bun, CPU painter | Bun, as shipped |
| --- | --- | --- | --- | --- |
| PSS, one app, 800x600 (MB) | 141 | 250 | 129 | 236 |
| PSS, one app, 1920x1080 (MB) | 154 | 263 | 140 | 252 |
| 2nd / 3rd app, 800x600 (MB) | 73 / 71 | 138 / 127 | 65 / 65 | 131 / 129 |
| 2nd / 3rd app, 1920x1080 (MB) | 88 / 86 | 149 / 149 | 80 / 79 | 145 / 145 |
| JavaScript heap in use (MB) | 6.3 | 6.2 | 2.8 | 2.9 |
| Launch to React's first frame, wall (min / median ms) | 99 to 108 / 104 to 120 | 125 / 130 | 73 to 81 / 84 to 91 | 100 / 114 |
| Launch to first frame, CPU of the process (min / median ms) | 152 to 163 / 161 to 185 | 264 / 270 | 131 to 140 / 144 to 154 | 223 / 243 |
| One-row change in 1,000 rows: CPU (median, worst of 30 ms) | 19.1, 39.9 | 20.9, 40.8 | 38.1, 74 | 40.0, 68.2 |
| of which Rune's main thread / the JS thread (median ms) | 14.2 / 4.1 | 15.1 / 4.2 | 22.2 / 21.0 | 25.2 / 21 |
| of which React's commit / the bridge / Rune's view (median ms) | 0.20 / 0.07 / 2.8 | 0.20 / 0.07 / 3.1 | 0.20 / 0.10 / 2.8 | 0.20 / 0.10 / 3.5 |
| write to frame (median ms) | 17.9 | 18.3 | 16.6 | 19.9 |
| ops, bytes, React row renders | 1, 54, 1 | 1, 54, 1 | 1, 54, 1 | 1, 54, 1 |
| Toggle one task: CPU (median, worst ms) | 4.8, 9.1 | 4.8, 6.8 | 15.6, 22.5 | 16.3, 23.2 |
| ops, bytes, React row renders | 4 to 5, 438, 1 | same | same | same |
| Click to presented frame, inspect action (median / worst of 30 ms) | 4.2 / 6.2 | 3.8 / 5.7 | 3.9 / 6.0 | 3.9 / 5.6 |
| Click to presented frame, real pointer (median / worst of 30 ms) | 3.4 / 5.3 | – | 3.6 / 6.7 | – |
| Frames during a 2 s JavaScript block | no gap; same rate as at rest (see below) | same | same | same |
| 200 characters typed with no delay: lost or reordered | 0 | 0 | 0 | 0 |
| Idle CPU / wake-ups per second / threads | 0 % / 4.4 / 26 | 0 % / 2.4 / 44 | 0.2 % / 95 / 31 | 0.1 % / 104 / 49 |
| Load average before / after | 1.11 / 0.95 | 0.95 / 0.65 | 0.65 / 0.89 | 0.89 / 1.08 |

Start-up ranges come from three sets of seven runs (the matrix and an interleaved rerun,
`run/st-*` in the machine); one further Node set gave 58 ms wall and 91 ms of CPU and did not
reproduce.

### Memory with one malloc arena, and where it goes

glibc gives every thread its own malloc arena; the Rune proof found that this alone inflates
Rune's PSS by 30 MB. With `MALLOC_ARENA_MAX=1` (CPU painter, `results/bench-*-cpu-arena1.json`):

| | Node | Bun |
| --- | --- | --- |
| PSS, one app, 800x600 / 1920x1080 (MB) | 101 / 114 | 92 / 105 |
| 2nd / 3rd app, 800x600 (MB) | 31 / 30 | 29 / 29 |
| 2nd / 3rd app, 1920x1080 (MB) | 44 / 45 | 42 / 43 |
| An idle runtime that starts one worker, nothing else (MB, `results/mem-baseline.json`) | 51 (63 default) | 36 (38 default) |
| So Rune, the addon and the app (MB) | about 50 to 63 | about 56 to 69 |

The JavaScript heap of the running demo is 6 MB on Node and 3 MB on Bun; React's share of memory
is small. The runtime is the largest single cost, and the second isolate (the launcher's) is part
of it.

### Animation while JavaScript is blocked

On the Motion tab (a spinning gradient, three drifting blobs under a backdrop blur), the frame
counter was sampled every 100 ms. While the app's JavaScript spun for 2 s, every sample showed 2
to 5 new frames: there is no gap. A control run (`dev/block_control.py`,
`results/block-control-node.json`) compared the rate at rest, while the app's JavaScript spins,
and while another process spins: 34 to 47, 32 to 46 and 34 to 45 frames per second. The CPU
painter in this VM paces at 30 to 47 fps either way; the JavaScript thread has no effect on it.

### Next to the pure-Rust Rune demo and React on Blitz

From the Rune proof (`spike/kit-rune` README, same machine, CPU painter) and `desktop/bench`
(React on Blitz):

| | This layer, Node | This layer, Bun | Pure-Rust Rune task list | React on Blitz, Node | React on Blitz, Bun |
| --- | --- | --- | --- | --- | --- |
| PSS, 800x600 (MB), default / one arena | 141 / 101 | 129 / 92 | 84 / 52 | 79 | 64 |
| PSS, 1920x1080 (MB), default / one arena | 154 / 114 | 140 / 105 | 66 / 58 | 101 | 87 |
| Each further app, 800x600 (MB), default / one arena | 71 to 73 / 30 to 31 | 65 / 29 | 38 to 43 / 9 to 14 | 22 | 15 to 17 |
| Each further app, 1920x1080 (MB), default / one arena | 86 to 88 / 44 to 45 | 79 to 80 / 42 to 43 | 49 to 55 / 21 to 33 | 38 to 43 | 34 to 36 |
| CPU to first frame (min ms) | 152 | 131 | 25 | 85 | 76 |
| CPU per one-row change, 1,000 rows (ms) | 19 (median; 40 worst) | 38 (74 worst) | 5.3 to 16.8 | 19 to 27 | 22 to 30 |
| Click to new pixels (ms) | 3 to 5 | 4 to 7 | 1.4 to 2.0 (inspect action) | – | – |
| Hot reload, save to frame (ms) | 15 to 26 | 11 to 24 | (Rust: rebuild) | 153 median | – |
| Idle CPU / wake-ups per second | 0 / 2 to 4 | 0.1 to 0.2 % / 95 to 104 | 0 / 2 to 4 | 0 / 0 | 0.1 to 0.3 % / 100 to 150 |
| Ships | 147 MB runtime + 40 MB addon + 0.18 MB JS | 103 MB runtime + 40 MB addon + 0.18 MB JS | 39 MB binary | 153 MB runtime + 22 MB addon + 0.2 MB JS | 107 MB runtime + 22 MB addon + 0.2 MB JS |

Reading it:

- **Per interaction this layer is as cheap as pure Rune plus a few milliseconds of JavaScript.**
  The one-row change is 19 ms of CPU on Node, of which 14 ms is Rune's main thread (the Bench tab
  keeps 1,000 rows in one non-virtualised scroll, so Rune re-lays out and repaints a tall
  column; its view takes 2.8 ms) and 4 ms the JavaScript thread (SQLite write and re-query 1.6 ms,
  React's commit 0.2 ms, the bridge 0.07 ms, the rest React's render and scheduling). The patch is
  one op of 54 bytes.
- **Bun's JavaScript thread is about five times slower than Node's on these interactions** (21 ms
  against 4 ms for the one-row change, 16 ms against 5 ms for the toggle), although its SQLite
  write and query are faster (0.9 against 1.6 ms). We did not trace where JavaScriptCore spends the
  time; React's commit is 0.2 ms on both, so it is in React's render and scheduling or in the
  worker's event loop. Bun also wakes about 100 times per second at rest, as the Blitz bench found.
- **Memory is the cost of carrying a JavaScript runtime**: Rune and the app are about 50 to 65 MB,
  the runtime 36 to 63 MB more. With one malloc arena a further app costs about 30 MB at 800x600.
  As shipped, the software GPU device Rune loads on a machine without a GPU adds about 110 MB, as
  the Rune proof found; on a real GPU this becomes the driver's cost, which we could not measure.
- **Start-up is slower than both comparisons**: 131 to 163 ms of CPU, against 25 ms for pure Rune
  and 76 to 85 ms for React on Blitz. It was not broken down; the likely parts are the runtime's
  start, a second isolate for the worker, loading the 177 KiB bundle and SQLite, and Rune's 25 ms.
  The wall time to React's first frame is 73 to 108 ms.
- **The addon is 40 MB** (Rune's release profile, stripped), the same size as a Rune app binary; it
  could be shared by every app on the system.

## Hot reload

React Fast Refresh in the app's worker through Vite's module runner (no browser, no dev server
port, no websocket), with the Tailwind transform in the same pipeline. Save-to-frame is the time
from the file's modification time to Rune presenting the frame with the update
(`Tx::after_presented`), three runs each (`dev/hmr.py`, `results/hmr-*.json`; load average 0.1 to
0.6):

| Edit | Node (ms) | Bun (ms) | State kept? |
| --- | --- | --- | --- |
| A class (`text-xl` to `text-2xl`) | 21, 21, 20 | 24, 16, 23 | Yes (count kept; label height changed) |
| Handler logic (`c + 1` to `c + 2`) | 26, 19, 15 | 24, 20, 16 | Yes (count kept; the next click adds 2) |
| A new `useState` in the component | 18, 17, 15 | 11, 17, 20 | No, by design: Fast Refresh remounts a component whose hooks changed |
| A shared component file (`ui.tsx`, `Button`) | 19, 21, 16 | 21, 22, 16 | Yes |

The Rust host and the window never restart (the same process throughout; checked per run). The
dev mode starts in 281 ms (Node) and 369 ms (Bun) to the first frame, Vite included. Against the
earlier React proof on Blitz: 153 ms median there. The difference is mostly that this host
applies a few ops instead of re-laying out a document.

## Code on the UI thread (Q74)

**Built (a): declarative bindings.** Three props cover the common cases without running any
JavaScript per frame:

```tsx
<scroll scrollValue="feed">...</scroll>
<view bind={[{ p: "opacity", src: "feed", i: [0, 120], o: [1, 0.25] },
             { p: "scale",   src: "feed", i: [0, 120], o: [1, 0.9] }]}>header</view>
<view drag={{ axis: "x", value: "card", spring: [0.55, 0.4] }}>Drag me</view>
<text bind={[{ p: "opacity", src: "card", i: [-120, 0], o: [1, 0.2] }]}>Left: revealed</text>
```

The scroll offset and drag position become named values in the host; bindings map them through
piecewise-linear interpolation onto opacity, scale, rotation, blur or offset, through Rune's
`Live` values, each frame, in Rust. Measured with a real pointer: during scrolling and dragging,
**0 React commits and 0 events reached JavaScript**; the drag value followed the pointer to −120
and sprang back to 0 on release (`results/checks-*.json`, screenshot
`results/check-drag-and-scroll-linked.png`).

**Not done (b): an embedded interpreter per frame.** Not measured, for lack of time. The sketch:
a worklet is a function marked by a directive (`"worklet"`), extracted at build time by the same
oxc pass that compiles classes (its closure must be literals or named shared values, checked at
build time), serialised to source, and installed on a node as a prop; the host would evaluate it
in a small embedded engine (QuickJS-ng, about 6 to 8 MB per the Rune proof; Rune's own sandboxed
interpreter is the other candidate) once per frame with the bound values. The declarative bindings
above cover scroll-linked headers, parallax, swipe-to-reveal and pull-to-refresh without it.

## Answers

### What an app developer cannot do through this layer that pure-Rust Rune can

| Gap | What it would take |
| --- | --- |
| Images, SVG, canvas drawing, charts | An `<image>` element is a small addition (Rune has images); canvas and paths need a drawing protocol (a display list as ops) |
| Rune's component library (`rune-kit`: menus, popovers, selects, date pickers, code editor, markdown) | Expose each as an intrinsic element with props; or rebuild them in React on our primitives (more work, our look) |
| Overlays, popups, more windows, drag and drop between apps | Ops for windows and overlays; the host keeps one tree per window |
| Rich text (spans with styles, links in text, strike ranges) | A `<span>`-like child of `<text>` mapped onto Rune's rich text |
| Grid layout, per-side borders, radial gradients, fractional insets | Mapping table work (Rune has them) |
| General per-frame code (worklets) | See Q74 (b) |
| Gestures beyond press, drag and scroll (pinch, long press), keyboard shortcuts and commands | Events and props in the protocol; Rune has them |
| Reading layout synchronously during render | Not possible across threads by design; `measure` publishes a rect that can be read with `native.rect(node)` after the frame |
| Variable-height virtual rows | Rune's `virtual_rows` measures rows; our component assumes a fixed height and would need a measured-height cache |
| Rune's theme system (`rune-core::theme`) | Tokens live in the app's Tailwind CSS instead; a bridge could generate the `@theme` block from a Rune theme |

### React versus a signals runtime (Solid style)

Where React's model cost something, measured:

- **Patch volume did not suffer.** React with keyed, memoised rows sent 1 op (54 bytes) for a
  one-row change in 1,000 rows and 4 to 5 ops (about 440 bytes) for a task toggle (the checkbox's
  style, its text child, the label's colour, the open count). A signals runtime would send the
  same ops; the protocol is the boundary, not the runtime.
- **Render work is small but structural.** The one-row change re-rendered one row component
  because live-query keeps row identity and the rows are `memo`; without `memo` React would
  re-render all 1,000 row components (we did not measure that variant). A signals runtime gets the
  equivalent without the developer writing `memo`. React's commit took 0.2 to 0.3 ms per
  interaction; the bridge 0.07 to 0.1 ms; the rest of the JavaScript thread's 2 to 4 ms is the
  SQLite write, the query re-run and React's scheduling. Rune's work (2.8 ms view, then paint) is
  most of the CPU, and does not depend on the runtime.
- **Controlled inputs** needed the sequence-number fence in either model, because the field lives
  on another thread; React's re-render per keystroke costs about one commit of a few ops.
- **Memory**: React, react-reconciler and the scheduler are 139 KiB of the 177 KiB bundle (`results/bundle-parts.txt`); the JavaScript
  heap of the running demo is 6.5 MB. A signals runtime would save little of the total, which is
  dominated by the JavaScript runtime itself.

The React Compiler was not tried: our pipeline uses oxc (dev) and esbuild (production), not
Babel, and the compiler is a Babel plugin, so turning it on means adding a Babel pass to both, not
a one-line Vite change.

### How much depends on Rune internals

No Rune file was patched and nothing reaches into private modules. What the host uses, all
public API at the pinned revision:

- `App`, `AppSpec` (with `poll`), `App::args`, `App::handle` / `AppHandle::update_if`, `Cx::system_dark`,
  `Cx::window_size`, `Tx::after_presented`, `Tx::live_only`, `Tx::focus`, `Tx::blur`, `Tx::scroll_to`.
- Element builders and modifiers (layout, paint, text style, interaction states, `motion`,
  `transition`, `looping`, `matched`, `backdrop_blur`, `virtual_rows`, `on_scroll_offset`,
  `on_drag`, `drawn_rect_into`, `live_*`), `rune::memo::memo_with_hash`, `Live`, `text_input`,
  `TextEdit`, `edit_access_opt`.
- The `tooling` feature for `--inspect-socket` (tests only).
- Rune's vendored forks of wgpu, winit, naga and parley through `[patch.crates-io]`, as every Rune
  app must.

Surprises worth knowing: `LoopSpec::slide` takes fractions of the element's own size, not points
(the Rune proof's blur demo used points, so its blobs left the stage); a memo's id becomes the
element's key; and the inspect socket's `window.appearance` acts only on headless windows.

To keep the layer working across Rune revisions: the host is one crate of about 1,200 lines
whose Rune calls are concentrated in `lib.rs` and `style.rs`; pin a revision, run the demo's
checks (`dev/checks.py`, `dev/bench.py`, `dev/hmr.py`) on each bump, and keep the protocol stable
so JavaScript never sees Rune's API. Since Rune takes no pull requests, gaps (a `with_any_thread`
event loop, a live appearance switch for tests) are worked around in the host, not fixed upstream.

### From this proof to a layer for outside developers

Rough estimate for one experienced engineer, with agents doing most of the writing:

| Piece | Work |
| --- | --- |
| Host: images, rich text, overlays and popups, more windows, keyboard shortcuts, gestures, focus API, variable-height virtual rows, error recovery | 4 to 6 weeks |
| Tailwind mapping: grid, per-side borders, radial gradients, fractional insets, `space-*` and `divide-*`, `sr-only`, more filters; tests over Tailwind's class list | 2 weeks |
| React layer: events with React's semantics (bubbling, `preventDefault`), refs to native nodes, Suspense and transitions checked, DevTools, error overlays in dev | 3 to 4 weeks |
| Component library in React on these primitives, with our look | 4 to 8 weeks |
| Data: live queries with joins and table inference from SQL, migrations, a sync story | 2 to 3 weeks |
| Packaging: a CLI (`create`, `dev`, `build`), the addon per architecture (x86_64, aarch64), the runtime choice, BuildStream elements | 2 to 3 weeks |
| macOS check of the main-thread design, accessibility audit, documentation | 2 to 3 weeks |
| **Total** | **about 4 to 6 months** to something we could hand to outside developers |

## What another runtime must provide

From `packages/rune-react/src/platform.ts`, the only runtime-specific module:

1. Loading a Node-API addon (or an equivalent binding to `run`, `connect`, `apply`, `request`),
   and a second thread for JavaScript, since Rune owns the main thread.
2. A synchronous SQLite with prepared statements (`openSqlite`: `node:sqlite` or `bun:sqlite`).
3. A file watcher (`watchPath`) for writes from other processes.
4. A synchronous write to stderr (`log`), because a worker's console is relayed through the blocked
   main thread.
5. `queueMicrotask`, `setTimeout` and `performance.now` (all React's scheduler needs).

Both Node 26 and Bun 1.4 run the same bundle and the same dev pipeline unchanged.

## Escape hatches the demo needed

1. `style={{ w: 20 + count * 24 }}` for a width computed from state (the counter's bar): the same
   thing a web app does with `style={{ width }}`. `style` takes Rune's style fields, not CSS.
2. Our props for what is not a style: `layout`, `matched`, `bind`, `drag`, `scrollValue`,
   `spring`.
3. `<VirtualList>` instead of mapping 10,000 rows.
4. `CHIP[n - 1]`: classes held in an array, outside `className`. It works through the run-time
   table, with a build warning.

## Bugs and gaps

| Item | Kind |
| --- | --- |
| `<image>` element not built | Gap |
| The inspect socket's `window.appearance` does nothing on a live Linux window; the theme switch was measured through a test request that stands in for the portal signal | Rune tooling gap; worked around |
| A writer's first file event comes before its commit, and the commit's own event can be coalesced; fixed by checking `data_version` 5, 50 and 250 ms after an event | Fixed |
| `LoopSpec::slide` units are fractions of the element's size; our loops were in points at first | Fixed |
| A memo's id becomes the element's key; the first version lost the `testID` keys | Fixed |
| Classes in arrays outside `className` were not in the run-time table | Fixed (module-wide scan, as Tailwind's) |
| `space-*`, `divide-*`, `peer-*`, grid not mapped | Gap |
| Two JavaScript isolates per app (launcher plus worker) | Cost of the design; a native launcher binary that embeds the runtime would remove one |
| Backdrop blur on the CPU painter bleeds past the panel's sides in one screenshot | Rune CPU painter; not investigated |
| Events lack React DOM semantics (no bubbling, no `preventDefault`) | Gap |

## Telemetry and update checks

- npm: has an update notifier; turned off in the machine (`update-notifier false`, also `fund`
  and `audit` off).
- Vite 8: no telemetry found; it runs in middleware mode without a server, so it makes no network
  requests.
- Tailwind v4, esbuild, oxc-parser: none.
- Bun: run with `DO_NOT_TRACK=1`, Bun's documented opt-out of its crash reports and telemetry.
- Node: none.
- No Dioxus CLI was used.

## Running it

Inside the Linux machine (scripts assume the machine copy in `~/rr-spike`, synchronised by
`dev/sync.sh`):

```sh
dev/build-host.sh                       # the addon (reuses the Rune proof's build cache)
npm install && node dev/build.mjs        # dependencies and the production bundle
eval "$(dev/session.sh start 1)"         # a headless sway session
node dev/launch.mjs --bundle dist/app.mjs          # or: bun dev/launch.mjs ...
node dev/launch.mjs --dev app/src/main.tsx         # Vite + Fast Refresh
dev/bench.sh "node bun" "cpu shipped"    # measurements -> results/bench-*.json
python3 dev/hmr.py node; python3 dev/checks.py node; python3 dev/shots.py node
```

`dev/bench.py` takes `--runtime`, `--bundle` and `--painter`, so another runtime or another
renderer's bundle can be measured the same way.

## What is left in the machine

In the OrbStack Linux machine used for this work:

- `~/rr-spike`: the synchronised copy with `node_modules` (87 MB), the addon (40 MB), `dist/`,
  `run/` (databases and logs) and `results/`.
- The addon's build output in `~/rune-spike/target` (shared with the Rune proof's cache).
- `~/rr-build.log`.
- npm's cache in the machine's home folder.

Nothing on the Mac outside this folder. The scratch worktrees of `spike/kit-rune` and
`spike/react` used for reading were removed.
