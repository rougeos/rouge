# Proof: real React driving Native Shell

A time-boxed proof of whether unmodified React 19 can drive [Native Shell](https://github.com/longbridge/nsh) (NSH) 0.9.0, and how hard a React layer for app developers would be. Built and measured in a Fedora 44 aarch64 OrbStack machine on NSH's GTK 4 backend (the JavaScript layer is the same on every platform), with the headless sway session and tools of the earlier NSH proof (branch `spike/kit-nsh`).

## The answer

**Yes, and it is easy.** React 19.3 with `react-reconciler` 0.34, unmodified, runs on NSH's QuickJS engine and drives NSH's own renderer. It needed no shims and no patch to NSH.

- **The route:** (a), calling `nsh:rt` (the module compiled JSX calls) from a reconciler host config. Apps are not meant to import `nsh:rt`, but nothing stops it: the bundler leaves it external and the engine links it.
- **The size:** the host config is about 250 lines (`nsh-react/reconciler.ts`, about 400 with the two bridges below and React's boilerplate). Its core took under an hour, and it passed every check on its first run. The bundle needed one esbuild pre-pass, because NSH's bundler compiles all JSX for its own renderer.
- **What works, verified by running:**
  - a counter;
  - a controlled text field, with no characters lost when 200 are typed at full speed;
  - a keyed list where items are added, removed, reversed, rotated and one row is changed;
  - a tab switch that unmounts and mounts subtrees;
  - NSH's Tailwind `class` on every element, and NSH's AT-SPI tree on GTK;
  - two bridges: NSH's own virtualised `List` with React-rendered rows (10,000 rows), and NSH's Rust base components (`nsh/base` `Switch`) inside the React tree.
- **What `nsh:rt` 0.9.0 lacks:** a way to **remove a node** and a way to **set a text node's text**. Both can be built from what it has:
  - Removal: move the node into a throwaway detached view and let NSH's collector release it.
  - Text: replace the text node, or show it through a native signal (which leaks; see below).
  - The cost: a text change takes 6 ops instead of 1.
- **A 40-line patch** adds `remove` and `setText` to `nsh:rt` (`nsh-rt-remove-settext.patch`). With it, the ops match NSH's own: 1 op for a one-row change. Built and run here.
- **The run-time cost is React's own JavaScript, on QuickJS:**
  - A one-row change in a 1,000-row list takes about 2.4–2.8 ms of JavaScript, against 0.07–0.10 ms for NSH's signals. The ops sent are the same.
  - Mounting those 1,000 rows takes 10–12 ms of JavaScript against about 1.5 ms. The native commit is the same, about 5 ms.
  - The bundle is 146 KB of JavaScript (137 KB of bytecode), against 3 KB.
  - Memory is about +3 MB PSS idle and about +10 MB with 1,000 rows mounted.
  - Typing and native animation are unaffected.
- **How hard the rest is:** about 4 to 7 weeks for one engineer to reach a React layer we could hand to app developers. The hard parts are not the reconciler. They are:
  - hot update with state kept (React Fast Refresh);
  - NSH's components and navigation as React components with children;
  - NSH's reactive ownership, which this route cannot reach without NSH exporting `createRoot` and `runWithOwner`, or our patch.
- **Dependence on internals:** `nsh:rt` is internal ("apps never import it"). Its compatibility rule protects us anyway: every function a compiler ever emitted keeps its name, arguments and meaning, because old bundles call them. The `list` props and the bridges ride on less-protected behaviour.

## Seam findings (NSH 0.9.0 source, `crates/nsh-js/src/dom.rs` unless noted)

| Need | What exists | Where |
|---|---|---|
| Create an element | `element(tag)` → `Op::Create`; tags `view`, `text`, `input`, `scroll`, `image`, `list`, `stack`, `screen`, `modal`, ... | `element` l.1689; `Tag::from_name` in `nsh-core/src/ops.rs` l.93 |
| Create text | `text(value)` → `Op::CreateText` | l.1724 |
| Set a prop, **and change it later** | `prop(node, name, value)` → `set_prop`, which pushes a new `SetProp` / `SetStyle` / event op every call. Calling it again *is* "update this prop later". `class` is parsed at run time by the core (the bundler's class check is build-time only, `nsh-bundler/src/classes.rs`). `style` objects are decoded natively | `prop` l.2178, `set_prop` l.1754 |
| Attach / detach a handler | `prop(node, "onPress", fn)`; a non-function detaches (`set_event`) | l.1825, l.1927 |
| Insert before a sibling, **move** | `insert(parent, node, marker)`: a static node goes through `insert_before`, which unlinks it from its current parent first, so a node already in the tree moves (one `Op::Insert`) | `insert` l.2901, `insert_value` l.2689, `insert_before` l.1438 |
| **Remove** | **None exported.** `remove_child` exists (`Op::Remove`) but is `pub(crate)`, used by `components.rs` and `list.rs` only. Compiled JSX removes nodes inside its reactive inserts (`reconcile`, Solid's `reconcileArrays`) | l.1575, l.1171 |
| **Set a text node's text** | **None exported.** `Op::SetText` is pushed only when a reactive insert shows a lone text again (`materialize` l.2576, `show` l.3161) | |
| Reactive variants | `bindProp`, `spread`, `cond`, `each`, and `insert(parent, fn)` all make render effects on NSH's native graph | l.2213, l.2269, l.3609 |
| Can apps import `nsh:rt`? | Yes in practice. It is a registered native module (`modules.rs` l.433) and the bundler keeps it external. It is undocumented for apps (`docs/dev/js-modules.md` l.40: "apps never import it"). NSH's TSX compiler rejects lowercase tags (`<input>`: "tags are PascalCase components"), but React's JSX is compiled before NSH's bundler sees it | probe in this proof |
| Compatibility | `nsh:rt` is append-only, and "every function any compiler ever emitted keeps its name, its arguments and what it does" (`docs/dev/compatibility.md` l.17, l.56) | |
| Engine globals | Present: `queueMicrotask`, `setTimeout`, `performance`, `WeakRef`, `FinalizationRegistry`, `TextEncoder`. Absent: `MessageChannel`, `setImmediate`, `structuredClone`, `window`, `document`. React's scheduler falls back to `setTimeout` by itself, so **nothing needed a shim** | probe in this proof |

The five routes:

- **(a) Call `nsh:rt` from a host config.** Open; taken. Everything maps directly except removal and text changes, which are built from `insert` and `text` (below).
- **(b) Drive everything through signals.** Open, but not needed. It is still useful in places: this proof tried it for text (one SetText op), and it is how React's data reaches NSH's `List` and NSH components (props as getters over native signals). Doing it for everything would put React's whole tree into NSH's reactive ownership, which is where this proof found a leak.
- **(c) A Rust module of ours that pushes core `Op`s.** Closed without patching. Node ids are handed out by `dom.rs` (`next_id`, even ids for JS) and mirrored in its `nodes` table and parent links; ops pushed from outside would desynchronise that mirror and its GC ownership. Rust modules get a `ModuleCx`, not the op queue (`docs/dev/rust-modules.md`).
- **(d) A small patch to `nsh:rt`.** Open; done as `nsh-rt-remove-settext.patch`. It adds 40 lines to `dom.rs`, `remove(parent, child)` and `setText(node, value)`, appended to `RT_EXPORTS` and built on the existing `remove_child` and `Op::SetText`.
  - Would upstream take it? Additive `nsh:rt` changes are allowed. But NSH's `AGENTS.md` and `CONTRIBUTING.md` say new directions need maintainer agreement first. They also require compat cases in `tests/compat/`, docs, and a design record in their private `nsh-docs`.
  - "A supported way for other renderers" is a new direction, so expect a discussion, not a drive-by merge.
- **(e) React in Node or Bun over the host channel.** Possible (`nsh/host`), but strictly worse. It adds a process and a serialisation hop per commit to the slowest link, and gains nothing, since React runs fine in the engine.

## How it is built

```
src/App.tsx, src/main.tsx      the React app (React JSX, hooks, keys, memo)
nsh-react/reconciler.ts        the host config and the two bridges
nsh-react/*.d.ts               types for nsh:rt and the intrinsic elements
dev/build.mjs                  esbuild: React JSX + React → app/gen/react-app.js (nsh, nsh:rt, nsh/* external)
app/App.tsx                    NSH's entry: `import "./gen/react-app.js"`; NSH bundles, compiles to bytecode, packages
app/*.test.tsx                 headless checks with NSH's own driver (`nsh test`, `--trace` for ops)
baseline/                      the same screens in NSH's TSX with signals
nsh-rt-remove-settext.patch    the optional NSH patch (Apache-2.0 code: kept as a patch, not copied in)
dev/                           sync, headless and interleaved runs, GUI session driver, memory and start-up script
```

The core of the host config:

```ts
import * as rt from "nsh:rt";           // namespace: a missing name would fail to link
const { element, text: textNode, prop, insert, list } = rt;
const rtRemove = (rt as any).remove, rtSetText = (rt as any).setText;   // only with the patch

function setProp(inst: Instance, key: string, value: unknown) {
  if (key === "children" || key === "key" || key === "ref") return;
  if (key === "className") key = "class";
  if (isEvent(key)) {                   // one native listener per event; it reads React's latest handler
    const has = typeof value === "function";
    if (has === inst.listening.has(key)) return;
    has ? inst.listening.add(key) : inst.listening.delete(key);
    prop(inst.node, key, has ? listener(inst, key) : undefined);
    return;
  }
  prop(inst.node, key, value);          // class, style, testID, role, value, ...: NSH decodes natively
}
function listener(inst: Instance, name: string) {    // discrete priority, rendered in the same engine turn
  return (e: unknown) => dispatch(() => inst.props[name]?.(e));
}
function trash(parent: NshNode, node: NshNode) {     // removal
  if (rtRemove) return rtRemove(parent, node);
  bin ??= element("view");              // a detached view per commit, dropped in resetAfterCommit:
  insert(bin, node);                    // NSH's collector releases it and what it holds
}
const hostConfig = {
  createInstance: (type, props) => create(type, props),       // element(type) + setProp for each prop
  appendChild: (p, c) => insert(p.node, c.node),
  insertBefore: (p, c, before) => insert(p.node, c.node, before.node),   // also moves
  removeChild: (p, c) => trash(p.node, c.node),
  commitUpdate(inst, type, prev, next) { /* setProp for changed keys; setText for <text> */ },
  shouldSetTextContent: (type, props) => type === "text" && isTextContent(props.children),
  // ... React 19's required boilerplate, unchanged from the React-on-Rune host config
};
```

A component is plain React. Host elements are NSH's own tags, in lower case, with NSH's props:

```tsx
const Row = memo(function Row({ item, onRemove }: { item: Item; onRemove: (id: number) => void }) {
  return (
    <view testID={`row-${item.id}`} class="flex-row items-center justify-between rounded-md bg-zinc-50 px-3 py-1">
      <text>{item.label}</text>
      <Button id={`remove-${item.id}`} label={`Remove ${item.id}`} onPress={() => onRemove(item.id)} />
    </view>
  );
});
// NSH's Rust base component and its native list, inside React:
<nsh component={Switch} accessibilityLabel="Wi-Fi" checked={on} onChange={(e) => setOn(e.checked)}
  class="h-6 w-11 rounded-full bg-zinc-300 p-0.5 checked:bg-indigo-600" thumbClass="... checked:translate-x-5" />
<nshlist data={rows} keyExtractor={(r) => String(r.id)} renderItem={(r) => <VirtualRow item={r} />} class="flex-1" />
```

### Text: three ways, and what each costs

| Mode | How a `<text>`'s string changes | Ops for a one-row change | Removed nodes released? |
|---|---|---|---|
| `replace` (default, no patch) | new text node inserted before the old; old trashed | 6 (a view for the bin, the text, two inserts, ...) | yes, on NSH's next garbage collection |
| `signal` (no patch) | one native signal per `<text>`, shown by `insert(node, () => sig())`; NSH updates it in place | **1** | **no: it leaks** (see below) |
| `patched` (with the patch) | `setText(node, value)` | **1** | yes |

**The leak in `signal` mode is a real finding.** NSH's reactive effects belong to whichever owner is current when they are made. A React commit has none, and NSH does not export `createRoot` or `runWithOwner` to apps; they are test-only (`reactive.rs` l.1007). So the insert effect is never disposed and keeps its text node and `<text>` alive. In the churn test, live nodes climbed from 931 to 2,650 over two mounts and unmounts of 1,000 rows. In `replace` mode they fell back to 40.

The same ownership rule bit the virtualised-list bridge. A React render run *inside* an NSH `effect` makes reactive inserts owned by that effect, which disposes them when it re-runs, so the row stopped updating after one change. The fix:
- draw the row once under the cell's own root (`list.rs` gives each cell one);
- re-draw it from a microtask, after React's commit. React also defers a nested root's render during the parent's commit.

### Removal

The removal trick does release nodes, but only when NSH's QuickJS cycle collector runs. Live nodes grow by about 20–30 per List↔Basics cycle and drop back at the next collection (to 33 in `replace` mode, 133 in `patched` mode; the difference was not investigated).

## Measurements

Headless, with NSH's own driver and trace (`nsh test --trace`: JavaScript time per event, ops per commit, live nodes):
- run with the prebuilt `nsh` 0.9.0, and with the patched CLI built from source at the same version;
- 3 interleaved rounds (`dev/compare.sh`), machine quiet (load average 1.4);
- trimmed traces in `results/traces/`.

| | Signals baseline (NSH TSX) | React, `replace` | React, `signal` | React, `patched` |
|---|---|---|---|---|
| One-row change in 1,000 rows (`<Each>` vs `memo` rows): JS per event | **0.07–0.10 ms** | 2.7–2.8 ms | 2.7–2.8 ms | 2.4–2.5 ms |
| ... ops sent | 1 | 6 | 1 | **1** |
| Mount 1,000 rows (tab switch): JS / native commit | 1.4–1.7 ms / ~5 ms | 11.4–11.5 ms / ~5 ms | 11.8–12.1 ms | 10.4–10.6 ms |
| 10,000-row native `List`, one-row change (React rows): JS / ops | not measured | 0.53–0.59 ms / 7 | 0.52–0.57 ms / 2 | 0.43–0.48 ms / 2 |
| First frame in the engine (eval / total, headless) | 0.51 / 0.95 ms | 1.79 / 2.53 ms | | 1.79 / 2.29 ms |
| Bundle (JS / QuickJS bytecode) | 3.1 KB / 4.5 KB | 146 KB / 137 KB | | |

Notes:
- The signals baseline was also run on the patched CLI, at 0.07–0.08 ms per change: the CLI build is not what makes React's numbers.
- The one-row change is React re-rendering the list's parent and reconciling 1,000 keyed children, in QuickJS. React-on-Rune measured the same case under Node's JIT.
- An earlier run, made while another machine's build loaded the host, gave 5–9 ms for the same change. QuickJS has no JIT, so its JavaScript cost scales with whatever else the CPU is doing.

Packaged apps:
- Both apps were packaged with `nsh package --target linux` (prebuilt release runner) and run on GTK in the headless sway session, with `GSK_RENDERER=cairo`.
- Method (`dev/measure.py`): window-map time from sway IPC, and PSS from `smaps_rollup` 3 s after start, then 2 s after switching to the 1,000-row tab through AT-SPI.
- 10 runs each; the first run, a warm-up, is left out. Data in `results/gui-*.jsonl`.

| | Signals baseline | React |
|---|---|---|
| PSS, idle (median) | 85.9 MB | 89.2 MB (+3.3) |
| PSS, 1,000 rows mounted (median) | 89.6 MB | 100.1 MB (+10.5) |
| Window mapped (5 runs with the IPC fixed) | 296–421 ms | 299–871 ms |

The window-map times were taken while other OrbStack machines loaded the shared CPUs (load average 7 to 12), so they say only that both start in about a third of a second when the machine is quiet. The engine-side numbers above are the reliable start-up comparison: React adds about 1.3 ms of evaluation.

**Typing:** 200 characters were typed into the React-controlled field through a real Wayland virtual keyboard, once at 5 ms per key and once with no delay. Both times **none were lost**, and the derived label matched the typed string exactly (read through AT-SPI). NSH applies a controlled `value` only if it is based on the field's latest edit (`docs/dev/elements.md`, "Controlled inputs"), so React gets this for free. The edit-number protocol the Rune layer needed is not needed here.

Screenshots: `results/shots/01-basics-gtk.png` (first frame), `02-after-input.png` (after the clicks and 200 characters), `03-list-after-edits.png` (keyed list after add, remove, reverse, change), `04-big-list.png`.

## What does and does not come along

| NSH feature | Under React | How / evidence |
|---|---|---|
| Host elements, Tailwind `class`, `style`, `testID`, roles, labels, events | **Yes, directly** | props pass through `prop()`; NSH parses classes at run time. Verified |
| Controlled inputs | **Yes**, no loss | NSH's native edit counts. Verified |
| Virtualised list (`List`, `nsh:rt` `list`) | **Yes, through a bridge** | `<nshlist>`: NSH's own recycling list with each cell a React root, re-rendered when the core rebinds the cell. Verified with 10,000 rows; a row change re-renders one cell. Gaps: cell roots do not inherit React context (switch to portals), cells must be drawn outside NSH effects (done) |
| Unstyled base components (`nsh/base`: Switch, Checkbox, Select, Tabs, Dialog, ...) | **Yes, through a bridge, not as intrinsic elements** | `<nsh component={Switch} ...>` calls the component as compiled JSX does (`nsh:rt` `component`), with props as getters over native signals. Verified with `Switch` (controlled, events). They cannot be intrinsics: they are Rust components behind JS functions, not tags. Gaps: React children into their slots (needs portals into holder nodes); their effects are not owned (no `createRoot` exported), so they are only released by GC; refs |
| Animation (transitions, springs, keyframes, `Animated` values) | **Mostly yes** (read, not run) | `transition-*` and `animate-*` classes and `style` work through `prop` (the Switch's `transition-transform` is one). `createAnimatedValue` values go in `style` and are kept with the view (`retain_style`). Layout animation and shared-element transitions are props or commands on nodes (`animateLayout` node method), so reachable; not verified |
| Rust components of the app (nshm) and native components | **Yes, through the same bridge** (read) | they are JS functions or `<native>` tags with props, like `nsh/base`'s |
| Navigation (`NavStack`, `<stack>`, `<screen>`, `Sheet`) | **Partly** (read) | `<stack>` and `<screen>` are host tags React can create. NSH's navigators are components whose screens are render functions, so they need the component bridge with React children. Not built |
| Windows (`<Window>`) | **Partly** (read) | a component (`dom.rs` counts declared windows at mount); same bridge. Not built |
| Error boundaries | **React's own work** (read) | React error boundaries catch render errors. NSH's `ErrorBoundary` is a reactive-owner boundary and does not see React. Event-handler errors go to NSH's handler-owner logic |
| Hot update | **Reload only; no Fast Refresh, state lost** (read, not run) | the pre-built React bundle is one module to NSH's hot runtime (`hot.rs`). An edit re-runs it, and a `mount` "made again" with a different function is "undone and made anew", so React state is lost. NSH keeps state only for its own compiled component proxies and marked top-level signals. Fast Refresh needs per-module bundling under NSH's hot runtime, the react-refresh transform (NSH's bundler is Oxc and rolldown, which do not emit it), and a call to `performReactRefresh` after NSH re-runs modules. None of this exists |
| `nsh test` (headless driver), AT-SPI on GTK | **Yes** | all checks here ran on it. `testID` is still not exposed over AT-SPI on GTK (known from the earlier proof) |

## Estimate: from this proof to a React layer for app developers

| Piece | Work | Rides on |
|---|---|---|
| Reconciler hardening: refs (NSH node methods: `focus`, `measure`, `scrollTo`), event payload types, `hideInstance` for Suspense (`display: none` untested), portals, dev warnings | 3–5 days | `nsh:rt` `element`, `prop`, `insert`, `text` (protected by compatibility) |
| Removal and text | 0 days with the patch upstream; else keep `replace` mode (6 ops per text change) | the patch, or the detached-view trick, which relies on GC release (documented in `dom.rs`, not in the compatibility list) |
| JSX and bundling: a build step, or an NSH option to compile a package's JSX for React | 2–4 days ours; an upstream option is a conversation | NSH's bundler accepting a pre-built ES module (today it does) |
| Types: lowercase intrinsics generated from NSH's generated declarations (`.nsh/types`) | 2–3 days | NSH's declaration generator |
| Component bridge with children, slots and refs; navigation stacks and windows on it | 1.5–2 weeks | `nsh:rt` `component`, NSH's component calling convention (props as getters), and ideally `createRoot` and `runWithOwner` exported (an upstream ask) so bridged components are disposed, not just collected |
| Native list bridge: context through portals, item identity, sticky headers, `onViewableItemsChange` | 3–5 days | `nsh:rt` `list` and its props (internal, protected only as "what the compiler emitted") |
| Fast Refresh with state kept | 1.5–2 weeks | NSH's hot runtime (`nsh:hot`, internal) and its bundler's module output |
| Docs, examples, test helpers | 1 week | |
| **Total** | **about 4–7 weeks for one engineer**, plus following NSH's pace (about 100 commits a day per the earlier proof) | |

### How much rides on internals

**Protected:** the functions we call that compiled JSX already emits (`element`, `text`, `prop`, `insert`, `component`, `list`). The compatibility document freezes their names, arguments and meaning for any released version, because shipped bundles depend on them. That is a stronger guarantee than "internal" suggests.

**Not protected:**
- importing `nsh:rt` from app code at all;
- the detached-view removal relying on GC release;
- `list`'s prop set beyond what the compiler emits;
- the hot runtime;
- the ownership behaviour the bridges work around;
- the web backend, which has its own renderer (`nsh-platform-web` `browser/dom.rs`) and was not tried.

**Without the patch,** we depend on NSH never changing how a detached node is released. **With the patch upstream,** the layer is about as stable as NSH's own compiled output.

### What carries over from React-on-Rune

| Piece | Carries over? |
|---|---|
| Reconciler structure and React 19 host-config boilerplate (priorities, the suspense and transition stubs, `bindToConsole`) | **Yes, unchanged.** It was copied |
| Event priority handling | Yes, simplified: NSH calls handlers directly, so the JSON event dispatcher is gone |
| The patch protocol (nine ops), JSON batching, the Rust host | **Not needed.** NSH's renderer is the host; `nsh:rt` calls replace the protocol one for one |
| Controlled-input edit numbers | **Not needed.** NSH does it natively |
| Element names | Close: `view`, `text`, `input`, `scroll` exist under the same names. NSH's props (`class`, `accessibilityLabel`, `onChange` for text) replace Rune's (`tw`, `aria-label`, `onChangeText`). An alias table would let one app run on both |
| Tailwind transform (build time) | **Not needed.** NSH parses Tailwind v4 classes itself, at run time, and reports unknown ones at build time only in its own JSX (we lose that check; an esbuild plugin could reuse `nsh check`) |
| Virtual list component | **Replaced** by the bridge to NSH's native list, which is better: recycling and positions are native |
| Live queries (`db.ts`, React hooks over SQLite) | **Yes,** the hook layer is plain JS. It needs a SQLite module; the earlier proof's `kit-sqlite` nshm provides one |
| Preact adapter | The same idea applies: a DOM-shaped bridge over these `nsh:rt` calls. Not tried |

## What I could not do or did not verify

- **Hot update and Fast Refresh were not run;** the table above is from reading `hot.rs`.
- **Not verified:** animation, shared-element transitions, navigation and windows under React (read only); Suspense's `hideInstance` path.
- **Start-up window-map times are unreliable:** the shared machine was under load from other OrbStack machines. The engine's own first-frame numbers are reported instead.
- **One unexplained warning:** "a string in a `<View>` is not shown" appeared once in the headless App test after the base-component bridge was added. Its source was not found; nothing visible was missing.
- **Two GC questions:** why `patched` mode keeps about 100 more nodes after collection than `replace` mode, and what a long session's memory looks like.
- **Only the GTK backend was tried,** and only on aarch64.
- **The patched NSH was used headless only** (`nsh test`); no packaged runner was rebuilt with it.

## Reproducing

Inside the Linux machine, with `nsh` 0.9.0 on `PATH` and Node (only for esbuild):

```sh
dev/sync.sh <machine> <dir>       # from the checkout: copy sources into the machine
npm install
dev/headless.sh replace           # build, run the headless tests, print JS time, ops and live nodes
dev/compare.sh 3 [patched-nsh]    # interleaved baseline / React modes (/ patched CLI)
(cd app && nsh package --target linux -o ../pkg/react); (cd baseline && nsh package --target linux -o ../pkg/signals)
dev/gui.sh start 900 700; dev/gui.sh launch pkg/react/react-nsh/reactnsh run.log; dev/gui.sh tree reactnsh
python3 dev/measure.py results/gui.jsonl 6
dev/gui.sh stop
```

`dev/gui.sh` expects the earlier proof's `desktop/bench/session.sh` and `desktop/kit-spike-nsh/tools/` (branch `spike/kit-nsh`) extracted under `kit/`. `dev/vptr.py` is that proof's virtual pointer and keyboard, with the key delay made configurable.
