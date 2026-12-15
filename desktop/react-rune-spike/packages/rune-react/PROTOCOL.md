# The patch protocol between a JavaScript renderer and the Rune host

This is the whole boundary. The React host config (`src/reconciler.ts`) is one client of it; a Preact,
Solid-style signals or hand-written renderer can target the same four calls and the same ops.

## Calls (`src/platform.ts`, implemented by `host/src/lib.rs`)

| Call | Thread | What it does |
| --- | --- | --- |
| `run(title, width, height, rune_args)` | main | Opens the window and runs Rune's loop; blocks until the window closes. |
| `connect(onEvent)` | JS thread | Registers the event callback; waits up to 10 s for the window. |
| `apply(batchJson) -> opCount` | JS thread | One commit. Parsed on the JS thread, applied on the main thread before its next frame. |
| `request(json) -> json` | any | Synchronous reads the main thread publishes: `{"op":"stats"}`, `{"op":"rect","id"}` (with the `measure` prop), `{"op":"scroll","id"}`, `{"op":"value","name"}` (a scroll or drag value). Test only: `{"op":"appearance","dark":true\|false\|null}` stands in for the desktop portal's colour-scheme signal. |

## A commit

```json
{"seq": 12, "notify": false, "ops": [ ["c", 7, "view", {"tw": {...}, "ev": 1}], ["a", 3, 7, 0] ]}
```

`notify: true` asks for a `presented` event once the frame containing this commit is on screen.

## Ops

| Op | Meaning |
| --- | --- |
| `["c", id, kind, props]` | Create a detached node. Kinds: `view`, `text`, `input`, `scroll`, `vlist`, `raw` (a bare text node). Ids are chosen by the client, never reused. |
| `["u", id, {prop: value or null}]` | Patch props; `null` removes a prop. |
| `["t", id, text]` | Set a raw text node's text. |
| `["v", id, value, ackSeq]` | Set a controlled input's text. Ignored if the user has typed since the input event numbered `ackSeq`. |
| `["a", parent, child, before]` | Insert, or move, `child` into `parent` before `before` (0 appends). Parent 0 is the root. |
| `["d", parent, child]` | Remove `child` and delete its subtree. |
| `["f", id]`, `["b"]` | Focus a node, clear focus. |
| `["s", id, x, y]` | Scroll a scroll view. |

## Props

`tw` and `style` hold the style object the Tailwind transform emits (the same shape; `style` wins).
Its fields are listed in `host/src/style.rs`; `dark`, `sm` to `xxl`, `disabled`, `hover`, `press` and
`focus` are nested style objects resolved in Rust. Colours are `"#rrggbbaa"` or `{"l": light, "d": dark}`.

Other props: `id` (stable key for agents and accessibility), `role`, `label`, `checked`, `disabled`,
`focusable`, `ev` (bit mask of listened events: press 1, input 2, submit 4, focus 8, hover 16, scroll 32,
double press 64), `text`, `value`, `placeholder`, `secure`, `multiline`, `autofocus`, `spring`
(`[duration, bounce]`), `layout`, `matched`, `count`, `estimate`, `index` (virtual lists),
`scroll_value`, `bind`, `drag` (UI-thread bindings), `horizontal`, `measure`.

### UI-thread bindings (Q74)

- `scroll_value: "feed"` on a `scroll` publishes its vertical offset as the value `feed`.
- `drag: {"axis": "x"|"y"|"both", "value": "card", "spring": [d, b]}` makes the node follow the
  pointer while pressed and spring back on release; its offset is published as the value `card`.
- `bind: [{"p": "opacity"|"scale"|"rotate"|"blur"|"x"|"y", "src": "feed", "i": [in...], "o": [out...], "extend": false}]`
  maps a value through a piecewise-linear interpolation onto a property, each frame, in Rust.
  No event reaches JavaScript and no view runs while these move.

## Events (JSON strings to `onEvent`)

| Event | Fields |
| --- | --- |
| `press`, `dpress` | `id` |
| `input` | `id`, `v` (text), `seq` (bumped on each user edit) |
| `submit` | `id`, `v`, `seq` |
| `focus`, `hover` | `id`, `on` |
| `scroll` | `id`, `x`, `y` (only with the scroll bit) |
| `range` | `id`, `first`, `last`: the rows a virtual list shows; the client renders children with `index` props for them |
| `presented` | `seq`, `ms` (wall clock) |
| `error` | `message` |
| `closed` | |
