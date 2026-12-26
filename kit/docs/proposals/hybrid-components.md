# Hybrid apps: components written in Rust, used typed from TypeScript (T395)

**State: deferred** by the owner on 2026-12-22 (T395,
[D224](../../../decisions/D224-hybrid-apps-later.md)).

The owner,
answering the question this study put: "Let's not do this for now. We'll tackle hybrid apps later.
We can support full Rust or full TSX for the time being, and find the correct shape for hybrid once
we have more miles on the framework." So none of the options below is chosen, and the text is kept
as the starting point for when the question is opened again.

A study and a proposal for the owner. Nothing in it is built into the framework, and it decides
nothing.

**How claims are marked.**
- **(V)** verified: read in our code or docs at the commit this was written on.
- **(M)** measured: by the throwaway prototype of section 6.5, on the remote build machine.
- **(D)** documented by another project: read in its official documentation, linked in section 9.
- **(C)** conjecture: an estimate or a design not tried. Every size of work is (C).

## 1. In short

- **What a developer writes can be the same whatever is chosen underneath.** A Rust file in the
  app's `src/` declares a component: a props struct, a `tiwi!` style section, a function. The TSX
  imports it by its file, `import { WaveformRow } from "./waveform_row.rs"`, and uses it as any
  component of the app, with its props checked by the TypeScript compiler. Section 4 has the
  whole example on both sides.
- **The types are best taken from the compiled Rust.** The props struct's derive describes each
  field through the compiler, the app's library carries that description, and the app's build
  writes a declaration file beside the Rust file. TypeScript reads it for the `.rs` import
  (`allowArbitraryExtensions`, a TypeScript 5.0 option). The prototype does this for the worked
  example and type-checks a correct use and nine wrong ones with kit's own TypeScript (section 6.5).
- **Where the Rust component runs is the real choice.** There are three ways:
  - **A, on the interface thread, in the core**: what spec 13 section 6 proposes today.
  - **B, on the app's thread, beside React**: a second reconciler writing into React's batches.
  - **C, as WebAssembly on the app's thread**: B with no native code in the app.
- **My recommendation is B**, with the app's Rust built as one small library per architecture.
  The framework's shared native module loads it through a few C functions that speak the
  protocol we already have. The reasons are mine and are in section 10:
  - It keeps one update in one pass across the language line. A Rust handler that calls a TSX
    handler commits both sides' changes in the same batch.
  - It puts no app code on the interface thread, as D76 does for JavaScript.
  - It needs no change to the core, the backend or the protocol.
  - It is the same runtime an all-Rust app will run, driven by a different host.
- **Nothing should be built before the Rust interface itself (spec 13, section 5) has started.**
  Every option needs it, and the owner put it later (D203). What this proposal asks now is
  narrower. When the Rust interface is started, it should be written so that an outside host
  can drive it (props in, protocol operations out, events in), with no thread of its own.
- **The owner's questions** are in section 11: where a Rust component runs, where its types
  come from, how its native part ships, whether the generated declarations are committed, where
  a hybrid component gets its data at first, and when to start.

## 2. The problem

The owner, 2026-12-21, on this task:

"As part of the tooling, we might want to explore how we'll allow people to build hybrid apps:
how an app could write some components in Rust and then easily consume them fully typed on the
TS side."

What the framework's spec already says:

- **D58, how the owner expects the framework to be used:** "an app often starts in React, for
  iteration speed, and more of it moves to Rust over time. A hybrid app, sharing components
  between the two, should be possible." (spec 13, section 1)
- **D64:** the Rust interface is React-like: components are functions that re-run, local state
  in small copyable handles, elements built with builder methods, the React interface's names.
  It is a design with no app built on it yet. (spec 13, section 5)
- **Spec 13, section 6 (proposed, Q77):** "The app's Rust components are compiled into the app's
  host (the native module Node loads) and registered by name; the build generates a typed React
  component for each, from its Rust props. React passes props and children; the component runs
  in the core, on the UI thread, with no JavaScript per frame." It also says React components
  inside a Rust app are not planned.

The owner, 2026-12-21, to the apps' coordinator (T392):

"Apps can be JS for now if it helps with quick iteration time, but the core apps, mainly files
and store, might end up being rewritten in rust at some point so that we don't have to ship node
outside of flatpak."

And D203, the same day: "let's keep things TSX for now, with Node in the image. We'll move things
to Rust later when we've built confidence", and "I think we'll move the core components to Rust
anyway".

So the hybrid is the road between two states: apps in TSX now, some apps, the core components
and the image's own apps in Rust later, moved piece by piece.

## 3. What stands today

Read in our code **(V)**:

- **The protocol is the line between an interface and the core** (`docs/protocol.md`,
  `crates/core/src/protocol.rs`). The React renderer sends one JSON batch per JavaScript task
  (`packages/react/src/reconciler.ts`, `commitDone` and `flush`). The native module decodes it on
  the JavaScript thread (`crates/node-host/src/lib.rs`, `apply`). The backend applies it whole on
  the interface thread before a frame (`crates/backend-rune/src/lib.rs`, `submit`). The spec
  already says a Rust interface should drive "the same calls with the same operations".
- **Node ids are chosen by the client and never reused** (`kit_core::NodeId`, a `u32`). React
  counts them from 1 on its thread (`thread.nextId`). A second writer of the same tree needs ids
  of its own.
- **Every event goes through one sink** (`Backend::set_sink`). In the worker model, the default
  (D76), the sink is a Node-API thread-safe function that runs the app's `dispatch` on its
  thread. The backend already rewrites template-list events before the sink
  (`template::translate` in `emit`). There is a place to take events off, but none of it is meant
  for app code today.
- **Native element kinds are typed by hand.** A scene, a template list or a surface is a host
  element whose props are written out in `packages/react/src/elements.ts` (`SceneProps`,
  `TListProps`). A hand-written component wraps each one (`sceneView.tsx`, `templateList.tsx`).
  Nothing checks that those types agree with what the core decodes (`crates/core/src/props.rs`).
  A prop of the wrong shape gives the node its defaults and a warning on standard error.
- **The Rust interface does not exist.** `crates/kit` holds a README that says "not started". The
  one piece that exists is `tiwi!` (`crates/kit-macros`). It turns a style section into a type
  per component, with a method per variant and `style()` giving the core's own style type. The
  proposed Rust examples in `apps/canvas/examples/rust-proposed/` are text files. They show the
  intended shape: `pub fn setting_row(props: SettingRowProps) -> Element`, builder methods,
  `use_state`, `Callback<bool>`.
- **Two ways Rust-side drawing reaches an app today, both built into the framework:**
  - scenes: built-in GPU drawings chosen by name (`docs/scenes.md`);
  - the desktop's painter: a TSX app answering the compositor's requests (`docs/painter.md`).
  Neither runs app code written in Rust. `docs/scenes.md` lists "apps' own GPU code" as not
  decided.
- **An app ships its bundle against a shared framework.** D203 decides one framework Flatpak (Node,
  the native module, the launcher, the fonts) that apps depend on, and says "an app's own Flatpak
  carries only its bundle, declaration, icon and translations". The bundle and the native module
  "speak one protocol, which has no version yet" (`docs/making-an-app.md`). The interface version
  proposed in `proposals/app-skeleton.md`, section 5, is not built.
- **The interface thread runs no app code by default** (D76; `docs/threads.md`). The worker model
  keeps drawing, scrolling and motion going through a slow script, and draws a busy layer when
  events or a list wait past a limit. The interface-thread model is an option on Linux.
  `proposals/interface-thread-code.md` (section 6.4) says that Rust functions on the interface
  thread "cannot be stopped": they are trusted to be bounded, as the renderer is.

## 4. What a developer writes

The same in every option of section 5. That sameness is deliberate. A component written once in
Rust should be usable from TSX now and from a Rust parent later with no change (section 8).

The example is one track's waveform: a bar per peak, the part already played in the accent, and a
press or a drag on the bars to play from there. It has two values (`peaks`, `position`), an
optional flag (`isMuted`), one event (`onSeek`), children from TSX (the track's title), local
state (where a drag is now) and its own style.

### 4.1 The Rust file

`apps/music/src/waveform_row.rs`, in the three sections of `kit/docs/component-style.md` ("In
Rust"). Every name in it is the proposed Rust interface's (spec 13, section 5), not an API that
exists **(C)**:

```rust
use kit::prelude::*;

//
// Props.
//

/// One track's waveform: a bar per peak, the part already played in the accent, and a press or
/// a drag on the bars to play from there.
#[derive(Props)]
pub struct WaveformRowProps {
    /// Peak levels, 0 to 1, one per bar.
    pub peaks: Vec<f32>,
    /// Where playback is, 0 to 1.
    pub position: f32,
    /// Draw the bars dimmed. Absent reads as false.
    #[prop(optional)]
    pub is_muted: bool,
    /// A press or a drag on the bars asks to play from there.
    #[prop(arg = "position")]
    pub on_seek: Callback<f32>,
    /// Shown at the row's start: a title, an icon.
    pub children: Children,
}

//
// Style.
//

tiwi! {
    Layout = Row "
        items-center
        gap-3
        h-10
        px-3
    "

    Bars = Row "
        grow
        items-center
        gap-px
        h-8
    " {
        muted: "opacity-50",
    }

    Bar = view "
        w-0.5
        rounded-full
        bg-fill-1
    " {
        played: "bg-accent",
    }
}

//
// Component.
//

#[component]
pub fn waveform_row(props: WaveformRowProps) -> Element {
    let WaveformRowProps { peaks, position, is_muted, on_seek, children } = props;
    // Where a drag on the bars is now: drawn at once, told to the parent on release.
    let scrub = use_state(|| None::<f32>);
    let shown = scrub.get().unwrap_or(position);
    let played = (shown * peaks.len() as f32) as usize;

    Layout::new()
        .child(children)
        .child(
            Bars::new()
                .muted(is_muted)
                .role(Role::Slider)
                .label(t!("Playback Position"))
                .range(Range::new(shown, 0.0, 1.0))
                .on_track(move |e: TrackEvent| {
                    let at = (e.x / e.w).clamp(0.0, 1.0);
                    if e.phase == TrackPhase::Up {
                        scrub.set(None);
                        if !e.is_canceled {
                            on_seek.call(at);
                        }
                    } else {
                        scrub.set(Some(at));
                    }
                })
                .children(peaks.iter().enumerate().map(|(i, peak)| {
                    Bar::new().played(i < played).height(Length::share(*peak))
                })),
        )
        .into()
}
```

The crate around it is two small files. `apps/music/Cargo.toml` declares a library of kind
`cdylib` that depends on `kit` (section 7). `src/lib.rs` names the modules (`mod waveform_row;`).
`#[component]` registers the function itself, as the `inventory` crate does through a linker
section **(C)**. If that proves fragile in a library loaded at run time, `lib.rs` lists the
components in one line each.

### 4.2 The TSX that uses it

`apps/music/src/trackRow.tsx`, an ordinary component of the app:

```tsx
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { WaveformRow } from "./waveform_row.rs";
import { useTrack } from "./useTrack.ts";

//
// Props.
//

interface TrackRowProps {
  readonly trackId: number;
}

//
// Style.
//

const Title = tiwi.text`
  w-40
  text-sm
  text-primary
  truncate
`;

//
// Component.
//

export const TrackRow: FC<TrackRowProps> = props => {
  const { trackId } = props;
  const { track, position, seek } = useTrack(trackId);

  return (
    <WaveformRow peaks={track.peaks} position={position} onSeek={seek}>
      <Title>{track.title}</Title>
    </WaveformRow>
  );
};
```

- `useTrack` is the screen's controller (`kit/docs/app-structure.md`), in TSX, as today.
- A wrong prop is a TypeScript error where it is written: a missing `onSeek`, `position="half"`, a
  handler that takes a string, an unknown prop. The prototype checks nine such mistakes
  (section 6.5).
- `className="grow"` at the call site is allowed, as for any component from another module, and
  goes to the Rust component's root element.

### 4.3 What is generated

Beside the Rust file, `src/waveform_row.d.rs.ts`, written by the app's build (section 6). For an
import of `./waveform_row.rs` with `allowArbitraryExtensions` on, TypeScript looks for exactly this
name **(D)**. This is the prototype's output for its slightly larger version of the example,
trimmed to the props above, with section 4.1's doc comments **(M)**:

```ts
// Generated by kit-app from src/waveform_row.rs; do not edit.
import type { FC } from "react";
import type { ReactNode } from "react";

/** One track's waveform: a bar per peak, the part already played in the accent, and a press or a drag on the bars to play from there. */
export interface WaveformRowProps {
  /** Peak levels, 0 to 1, one per bar. */
  readonly peaks: readonly number[];
  /** Where playback is, 0 to 1. */
  readonly position: number;
  /** Draw the bars dimmed. Absent reads as false. */
  readonly isMuted?: boolean;
  /** A press or a drag on the bars asks to play from there. */
  readonly onSeek: (position: number) => void;
  /** Shown at the row's start: a title, an icon. */
  readonly children: ReactNode;
  /** One adjustment at the call site (kit/docs/component-style.md), given to the component's root. */
  readonly className?: string;
  readonly testID?: string;
}

export declare const WaveformRow: FC<WaveformRowProps>;
```

The module behind it, the one the dev server and the bundler serve for `./waveform_row.rs`, is a
few generated lines. What it holds depends on the option (section 5). In every option it names
the component, the handlers and the slots, and a hash of the description, so that a bundle and a
native part built from different sources are caught at start (section 7.4).

### 4.4 The rules of the declaration

**Names.**
- Rust names stay Rust's: `is_muted`, `on_seek`, `waveform_row`, `WaveformRowProps`.
- The generator gives TypeScript its own: `isMuted`, `onSeek`, `WaveformRow`. The component's name
  is the function's in PascalCase.
- The house rules hold on both sides. A boolean is a predicate (`is_muted`), handlers come after
  values, and American spelling is checked on the generated names as on any exported name.

**Files.**
- A Rust file keeps Rust's naming, `waveform_row.rs`, and the TSX imports it by that name.
- The rule "one component a file" applies to Rust files as to TSX ones.
- `kit/docs/component-style.md` names files in lower camel case, and Rust would warn on a module so
  named. Keeping each language's own convention is my proposal, not a rule yet.

**Types**, proposed:

| In Rust | In TypeScript | Note |
| --- | --- | --- |
| `f32`, `f64` | `number` | |
| `i32`, `u32` and smaller | `number` | checked to be whole and in range where it crosses |
| `i64`, `u64` | not accepted as a prop | outside a number's exact range; an id is a `String` |
| `bool` | `boolean` | |
| `String` | `string` | |
| `Text` | `Text` (`@rouge-kit/intl`) | words the component shows, written localized (D95) |
| `Vec<T>` | `readonly T[]` | |
| `Option<T>` | `T \| undefined`, the key required | the house rule for "may be absent" |
| `#[prop(optional)] x: T` | `x?: T` | the field's `Default` when absent (booleans, lists) |
| `#[derive(Record)] struct` | an interface of `readonly` fields | nested records too |
| `#[derive(Record)] enum` of plain variants | a union of string literals | `MirroredRounded` gives `"mirroredRounded"` |
| `#[derive(Record)] enum` with data | a tagged union, `{ kind: "…", … }` | not in the prototype |
| `Callback<T>` | `(arg: T) => void` | `#[prop(arg = "position")]` names the argument |
| `Callback<(A, B)>` | `(a: A, b: B) => void` | |
| `Children` | `children: ReactNode` | section 4.5 |
| `Slot` (a named one) | a `ReactNode` prop | a trigger, a header |
| a handle | `ref?: Ref<WaveformRowHandle>` | imperative calls (focus, scroll); later |
| anything else | a compile error at the field | the type cannot cross |

- Every component also takes `className?` and `testID?`, as the library's components do.
- Handlers return nothing. A value returned from JavaScript to Rust is possible in option B only
  (it is one synchronous call there), and nothing needs it yet.

### 4.5 Children, both ways

- **TSX children inside a Rust component.** The component places `children` (or a named `Slot`)
  where it wants them, as `Layout::new().child(children)` does above. React renders the TSX
  children as it renders any; their nodes are inserted under the Rust component's slot.
  - A slot is a node of its own: an ordinary box that the Rust component styles like any
    element. A slot that adds no box (its children laid out as the parent's own) would need a node
    kind that layout passes through. The core has none today **(V)**, so that is later work.
  - The TSX children see React's context from above the Rust component, not anything of the
    Rust component's own. They are React's.
- **A Rust component inside a TSX tree** is the case above. Its subtree is Rust's, and React sees
  one element.
- **A Rust component inside a Rust component** is a function call in Rust, with no crossing. That
  is what makes a screen move to Rust piece by piece (section 8).
- **A TSX component inside a Rust app**, with no React above it: not planned (spec 13, section 6).
  Nothing here closes it off: a slot is filled by whoever renders it.

### 4.6 What crosses besides props

| | Crosses the line? | How |
| --- | --- | --- |
| Theme, light and dark, the window's width breakpoints | yes, for free | resolved in the core per node, by inheritance in the tree (`appearance`, `dark`); Rust's nodes are in the same tree |
| Styles | yes | `tiwi!` and Tiwi resolve the same classes to the same style objects; a shared test already compares the two resolvers (spec 13, section 7) |
| Localization | yes, with work | `t!("…")` in Rust and `<Tr>` in TSX must read one catalog; the core's paragraph arrangements already work on any text node. The Rust side of `@rouge-kit/intl` is not built (`proposals/localization.md`) |
| Focus, Tab order, the default and cancel actions, keys | yes | the core's, by node |
| Commands (`useCommandHandler`, scopes, the menu bar) | no | they are React context and a JavaScript registry, published with the `cm` op. A Rust component that owns commands waits for the Rust interface's own registry |
| `PressableContext` (D212): a menu's trigger | no | React context. A Rust component cannot be a TSX menu's trigger until the trigger is a slot or the context has a Rust twin |
| `<Fakes>` (D209) | no | section 5.4, "Lists and data" |
| Any other React context | no | the generated wrapper may read a context of the framework's and pass it as a hidden prop, case by case |

## 5. Where the Rust component runs

Three options. The developer's code of section 4 is the same in each. What differs is when the
component's work happens, on which thread, and so what a frame can show.

### 5.1 Option A: on the interface thread, in the core

What spec 13 section 6 proposes.

**How it works (C):**
- The wrapper renders a host element of a new kind: `["c", id, "component", {"name":
  "WaveformRow", "props": {...}, "ev": …}]`.
- While the backend applies a batch on the interface thread, the core mounts or updates the
  component through the app's library and applies its output in the same update. So React's
  changes and the Rust component's answer to them are in one frame.
- Events for nodes the Rust component made are taken off before the sink, on the interface
  thread, and handled there. A drag on the waveform scrubs at the display's rate even while the
  app's JavaScript is stuck in a 500 ms handler.
- When a Rust handler calls `on_seek`, the call becomes an event to JavaScript
  (`{"t": "call", "id", "name": "onSeek", "args": [0.42]}`), handled a task later.

**The generated module** renders the host element and keeps the handlers:

```ts
import { coreComponent } from "@rouge-kit/react";
export const WaveformRow = coreComponent("WaveformRow", "sha256:…", { handlers: ["onSeek"], slots: ["children"] });
```

**One pass.**
- One pass holds inside the Rust component and inside React, not across them.
- In the example, the release clears `scrub` at once, so the bars jump back to the old
  `position`. They move again when React's new `position` arrives, a frame or more later.
- The component would have to hold its scrub until the prop catches up: an optimistic state, the
  thing spec 10 says the app's pattern does without. It is the typing gap of `docs/threads.md`,
  moved into app code.

**Cost per update (C):**
- React to Rust: a prop patch in the batch, as for any element.
- Inside the component (a drag, a hover): nothing crosses at all.
- Rust to TSX: one event per call.

**Threads.** App code runs on the interface thread.
- A slow render or a loop holds the drawing. Then only the compositor can show the window busy
  (D72): in the worker model the framework draws the busy layer from that same thread.
- A panic can be caught at the library's edge. A loop cannot be stopped.
- "No file, network or database work in a component" becomes a rule that nothing checks.

**Lists and data.**
- A Rust component's template-list records never leave the interface thread.
- A Rust live query there would read SQLite on the thread that draws. Moving the read elsewhere
  makes its result arrive later: the asynchronous load D76 rules out for lists.

**What it asks of the framework (C):**
- In the core: a component host called while a batch is applied, a node kind and a call event
  in the protocol, and ids of its own for Rust's nodes.
- Events taken off before the sink, and the busy watchdog extended to calls into the library.
- Everything option B needs to load a library (section 7).
- About five to six weeks after the Rust interface exists.

**What it closes off:**
- One pass between a Rust component and the TSX around it.
- Values returned from a TSX handler.
- It sets a precedent of app code on the interface thread by default, which D76 avoided for
  JavaScript.

### 5.2 Option B: on the app's thread, beside React (recommended)

The Rust interface's runtime is a second reconciler on the thread where the app's JavaScript
runs. It writes protocol operations into the same batches as React.

**How it works (C):**
1. **Mount.** React creates an instance of the host type the wrapper names. The reconciler's
   `createInstance` asks the native module to mount `WaveformRow` with the props as JSON. The
   app's library runs the component, diffs nothing (it is new), and hands back its root's id, its
   slots' ids and its operations. The reconciler queues the operations in the current batch.
2. **Ids.** The Rust runtime takes ids from a range of its own (from 2³¹ up, proposed), so
   neither writer ever names the other's nodes.
3. **TSX children.** React's `appendChild(rustInstance, child)` goes to the slot's id, which the
   reconciler learnt at mount. The Rust runtime leaves a slot's children alone when it diffs.
4. **Props.** `commitUpdate` hands the new props to the library, which runs the component again
   and appends its operations. Handlers do not travel. The wrapper keeps the latest functions in
   a table per instance, and the props say which exist.
5. **Events.** The backend's events reach the app's thread as today. `dispatch` hands an event
   whose node is in the Rust range to the library, which runs the handler at once.
6. **One pass across the line.**
   - When the Rust handler calls `on_seek`, the runtime calls the TSX function synchronously,
     in the same task. React sets its state.
   - At the end of the task, React's commit (the new `position`) and the Rust re-render
     (`scrub` cleared) go out in one batch.
   - The frame shows both or neither. The example works as written, with no optimistic state.
7. **Rust's own state.** A `use_state` change marks the component. The reconciler's `flush` asks
   the library for its pending operations before it sends, so the Rust changes of a task join
   React's.
8. **Unmount and faults.**
   - `removeChild` of the instance tells the library to drop it, and React's `d` operation
     removes the subtree from the core.
   - A panic is caught at the library's edge. The instance draws nothing (an error box in dev
     mode) and `app-error` is logged, as for an error in JavaScript (`docs/threads.md`).

**The generated module:**

```ts
import { nativeComponent } from "@rouge-kit/react";
export const WaveformRow = nativeComponent("WaveformRow", "sha256:…", { handlers: ["onSeek"], slots: ["children"] });
```

**Cost per update (C), nothing measured, because the bridge is not built:**
- One Node-API call carrying the props as JSON. For 200 peaks that is about 2 KB, so encoding
  and decoding are microseconds to tens of microseconds.
- The Rust render and diff: microseconds.
- The operations come back as protocol JSON and join React's batch. The native module could
  later take them without JSON, since both are its own.
- An event costs one more call from `dispatch` into the library. There is no new thread hop.
- For comparison, the same component in TSX has React render and diff 200 elements.

**Threads.**
- No app code on the interface thread, as under D76.
- A long Rust render delays the batch exactly as a long React render does, and the worker
  model's busy layer covers both.
- Scrolling, motion, `follow` and the bindings go on, drawn by the interface thread, as for TSX.

**Lists and data.**
- A Rust component can hold a template list whose records it supplies itself (the `rd`
  operation). No JavaScript object is made for a row, and scrolling does no app work, as today.
- A React list (`vlist`) that Rust owns answers its `rows` request in the same task.
- A Rust controller with its own live query would read SQLite on the app's thread with its own
  connection, synchronously, as the JavaScript side does.
- "A write anywhere refreshes every live query" then needs the changed-tables notice to reach
  both languages: one channel in the native module that both subscribe to. That is new, and it
  meets T392 and T393 (schemas and migrations for apps outside JavaScript).
- `<Fakes>` cannot replace a Rust controller. Section 11, question 5, proposes that hybrid Rust
  components take their data as props at first.

**What it asks of the framework (C):**
- `@rouge-kit/react`: `nativeComponent`; a host type for Rust instances in the reconciler (create,
  update, children into slots, remove); events routed by id range; Rust's pending operations
  taken at `flush`. About a week.
- `crates/node-host`: loading the app's library at start, the version checks, the C functions of
  section 7.3, and calls back into the handlers. About a week.
- `kit-app` (or `kit-react` until it exists):
  - building the crate and writing the declarations (section 6);
  - a dev-server plugin that serves `.rs` imports;
  - hot reload by loading a new library and mounting again (section 7.5).
  About a week.
- The template's `--rust` variant, the checks, the canvas loading an app's library, docs. About a
  week.
- About four weeks in all after the Rust interface exists. The core, the backend and the
  protocol do not change.

**What it closes off:**
- A Rust component's own updates wait for the app's thread, as React's do. While a TSX handler
  runs for 500 ms, a drag on the waveform draws its scrub only afterwards. The interface thread
  still scrolls and animates.
- Per-frame Rust work stays with what already runs on the interface thread: the declared
  bindings, `follow` and scenes. Later it can also use Rust functions on the interface thread
  (`proposals/interface-thread-code.md`, section 6.4), which this option does not prevent.

### 5.3 Option C: as WebAssembly on the app's thread

Option B, with the app's Rust compiled to `wasm32-unknown-unknown` and run by the app's own
JavaScript engine. V8 runs WebAssembly.

**How it works (C):**
- The wrapper, the reconciler's host type, the ids, the slots and the batches are those of B.
- The app's bundle carries one `.wasm` for both architectures. There is no native part.
- The shared framework is untouched, and D203's "an app's own Flatpak carries only its bundle,
  declaration, icon and translations" stays true.

**The generated module** also instantiates the app's module once:

```ts
import { wasmComponent } from "@rouge-kit/react";
import app from "./app.wasm?init";
export const WaveformRow = wasmComponent(app, "WaveformRow", "sha256:…", { handlers: ["onSeek"], slots: ["children"] });
```

**Cost per update (C):** as B. Calls between JavaScript and WebAssembly are cheap. Props are
copied into the module's memory, and the Rust code runs somewhat slower than native.

**Limits:**
- The component reaches nothing native by itself: no SQLite, no files, no threads, no GPU.
  Everything goes through imports the framework would have to define, and a Rust live query
  would call back into JavaScript's.
- The Rust interface must build for two targets: native for an all-Rust app, WebAssembly for a
  hybrid one. Anything it does natively needs a WebAssembly twin.
- Toolchain: a WebAssembly target in the developers' set-up, in the workflow and in the image's
  build.

**What it asks of the framework (C):** B's reconciler work, a WebAssembly loader and the import
surface, and no C interface in the native module. About four weeks, and the import surface
grows with every native thing a component needs.

**What it closes off:**
- Native work in a hybrid app's Rust components.
- It does not exercise the native path that the all-Rust apps will run.
- It suits a component that only draws (a meter, a waveform, a chart). It does not suit the
  owner's stated case, Files and the store moving to Rust.

### 5.4 The three side by side

| | A: interface thread | B: app's thread (recommended) | C: WebAssembly |
| --- | --- | --- | --- |
| One pass, Rust and TSX together | no: a call to TSX is an event, a task later | yes: one task, one batch | yes |
| A Rust drag while TSX is stuck | keeps moving | waits for the app, as TSX does | waits |
| App code on the interface thread | yes | no (as D76) | no |
| Changes to core, backend, protocol | a host for components, a kind, an event | none | none |
| Native part per architecture | yes | yes | no: one `.wasm` |
| Database, files, threads from Rust | on the interface thread: should not | yes, on the app's thread | through imports only |
| Same path as an all-Rust app | if all-Rust apps also run there | if all-Rust apps run on an app thread; the runtime is the same either way | no |
| Framework work after the Rust interface (C) | 5 to 6 weeks | about 4 weeks | about 4 weeks, plus imports |

## 6. How the types get to TypeScript

Four ways, judged on the same questions.

### 6.1 T1: from the compiled declaration (recommended)

- **How.**
  - `#[derive(Props)]`, `#[derive(Record)]` and `#[component]` emit a description that the
    compiler fills in. Each field is described through a trait the runtime implements for every
    type a prop may have (`<f32 as TsType>::ts()`). An alias, a re-export or a record from
    another module is therefore resolved as the compiler resolves it. A type that cannot cross
    is a compile error at the field ("the trait `TsType` is not implemented for `X`").
  - The library exports the description through one C function (`kit_app_describe`).
  - After each build, the app's build reads it and writes one declaration per Rust file
    (`waveform_row.d.rs.ts`).
- **What the developer runs:** nothing new. `kit-app dev` rebuilds the crate on save for hot
  reload anyway, and writes the declarations with it. `kit-app build` and `kit-app check` do the
  same.
- **The editor sees a change** after the incremental build that the change needs to run anyway.
  In the prototype, a one-line edit was rebuilt and its declaration rewritten in 0.21 s, for a
  crate with no runtime **(M)**. A real app's crate will take longer, likely seconds **(C)**.
- **Handlers, optional props, unions, nested records, children:** all through the table of
  section 4.4, each from the Rust type itself. Refs are a handle type, later.
- **When the two disagree.**
  - Within one build they cannot: one description makes both the declaration and what the library
    accepts.
  - Across builds (a bundle built from one source, a library from another), the generated module
    carries the description's hash, and the library refuses a mount whose hash it does not have,
    naming the component and both builds (section 7.4).
- **Precedents (D):**
  - napi-rs, which we already use: its macro writes type data while compiling, and its build
    command collects it into `index.d.ts`.
  - UniFFI's library mode: the interface's description is embedded in the built library and read
    from the file. It is "platform and architecture agnostic", so a library cross-compiled for
    the other architecture can be described without running it.
  - The prototype loads the library instead, so it can describe only the machine's own
    architecture. Reading the description from the file, as UniFFI does, is the better final form
    **(C)**.

### 6.2 T2: read from the Rust source on save

- **How:** a tool reads the Rust files with a Rust parser (no compiler) and writes the same
  declarations. typeshare works this way **(D)**.
- **What the developer runs:** nothing. The dev watcher writes the declarations within
  milliseconds of a save **(C)**.
- **The editor sees a change at once.** This is its one advantage over T1.
- **The cost.**
  - It is a second reading of Rust that must agree with the compiler. It cannot see through an
    alias, a macro or a type from another crate unless it is taught each.
  - So the derive must refuse anything the reader cannot read, and the two must be kept equal.
    Mistakes show as a declaration that compiles and is wrong.
- **When the two disagree:** only a check that compares the reader's output with T1's description
  would catch it, and then T1 is built anyway.

### 6.3 T3: TypeScript first, Rust generated

- **How:** the props are written as a TypeScript interface (`waveformRow.props.ts`), and a build
  script generates the Rust struct. This is React Native's way: its codegen reads a typed spec
  written in TypeScript or Flow and generates the C++ props, event emitters and shadow nodes at
  build time **(D)**. Flutter's Pigeon is schema-first too, with the schema in Dart **(D)**.
- **The editor sees the TypeScript at once.** The Rust follows on the next check.
- **The cost:** the Rust component's interface lives in TypeScript. For the all-Rust end state, a
  component's props would stay declared in TypeScript for good, or be rewritten when the TSX
  around it goes. That works against the direction the owner has set.

### 6.4 T4: both written by hand, with a check

- **How:** the developer writes the Rust struct and the TypeScript interface. The build compares
  T1's description with the hand-written declaration and fails when they differ. Tauri's own
  documentation has the TypeScript side written by hand; typed bindings come from a third-party
  crate there **(D)**.
- **The cost:** everything is written twice, and the check is T1's generator in reverse.

### 6.5 The prototype (throwaway, not committed)

What was built **(M)**, under the worktree's gitignored `build/t395-proto/`, run on the remote
build machine in the workflow's container. It is outside kit's Cargo workspace, and it uses only
crates kit already locks (`syn`, `quote`, `proc-macro2`, `serde`, `serde_json`), built offline:

- **Macros.** `#[derive(Props)]` (with `#[prop(optional)]` and `#[prop(arg = "…")]`),
  `#[derive(Record)]` (structs, and enums of plain variants) and `#[component]`. They name no
  TypeScript type: each field is described through a `TsType` trait, as in T1.
- **The app's library.** A `cdylib` with stand-ins for `Callback`, `Children`, `Text` and
  `Element`, and the example's declaration. The example is larger than section 4's: it adds a
  list of nested records, `markers`, and an `Option` of a choice, `shape`. Its body does not run.
  It exports `kit_app_abi` and `kit_app_describe` as C functions.
- **The generator.** It loads the library with `dlopen`, as the framework's module would, checks
  its interface number, reads the description and writes `waveform_row.d.rs.ts`.
- **A TSX file using it as section 4.2 does**, and **a file of nine wrong uses**, each under
  `@ts-expect-error`: a missing handler, a string for a number, a handler taking a string, a
  string for a boolean, a record with a wrong field, a word not in the union, an unknown prop, a
  required `T | undefined` left out, strings for numbers in a list.
- **Checked with kit's own TypeScript**, through the `.rs` import under
  `allowArbitraryExtensions`. Then the declaration is loosened on purpose (the handler made
  optional), to show that the check fails when a mistake goes through.

Results, 2026-12-22, one run in a fresh slot (aarch64; the run's whole command took 3 s):

| Step | Result |
| --- | --- |
| Build of the macros, the library and the generator, from nothing (offline, release) | 1.9 s |
| The library (`cdylib`, release, not stripped) | 547 KB: stand-ins, `serde_json` and one description; no runtime, so not a guide to a real app's size |
| Load the library, check its number, read the description, write the declaration | 0.8 ms |
| A one-line edit to a doc comment: rebuild and write again | 0.21 s, and the new words are in the declaration |
| `tsc` 7.0.2, kit's, over the right use and the nine wrong ones | 0.20 s, no errors: the `.rs` import resolved to `waveform_row.d.rs.ts`, the right use passed, and each of the nine wrong uses was an error on its line |
| The same after loosening `onSeek` to optional on purpose | fails: `Unused '@ts-expect-error' directive` on the missing-handler line |

The declaration it wrote is in section 4.3, trimmed there to that section's props. The two
fields it adds come out as `readonly markers?: readonly Marker[]` (with
`export interface Marker { readonly at: number; readonly label: Text; }`) and
`readonly shape: BarShape | undefined` (with
`export type BarShape = "rounded" | "square" | "mirroredRounded"`).

What the prototype does not show:
- **The incremental times are for a crate with one component and no runtime.** A real app's crate
  depends on the Rust interface, and its rebuild after an edit is longer, likely seconds **(C)**.
- **An `@ts-expect-error` line proves that some error is reported there, not which one.** A real
  check would compare the messages.
- **It describes through `dlopen`, so only for the machine's own architecture.**
- **It does not run a component, mount anything or cross any event:** the run-time bridge is not
  built, as the brief asked.

## 7. Building, developing, shipping

### 7.1 Where the Rust lives

- In the app's folder: `apps/music/Cargo.toml` at the root, with the Rust files beside the TSX in
  `src/` and `src/lib.rs` naming the modules.
- One crate per app, a library of kind `cdylib`, depending on `kit` (the Rust interface), which
  brings `tiwi!`.
- No Rust file is needed in an app that has none: the template's `--rust` variant adds them.

### 7.2 How it is built and loaded: two ways

**L1: a small library per architecture, loaded by the shared framework (recommended).**
- `kit-app build` runs `cargo build --release` for the app's crate and puts the library beside
  the bundle (`dist/native/app.so`; the declaration names it).
- The framework's native module loads it at start, before the first render, and checks it
  (section 7.4).
- The library holds the Rust interface's runtime (hooks, the diff, the elements' builders, the
  compiled styles), `serde_json` and the app's components. It does not hold the core or the
  renderer: those stay in the shared framework.
- Its size is not measured. About a megabyte or a few is my guess **(C)**. The prototype's
  library, with stand-ins only, is in section 6.5.
- The app's library and the framework never share a Rust type. They talk through a few C
  functions carrying the protocol's JSON. So the Rust toolchain that builds an app need not be the
  one that built the framework. Rust has no stable ABI between separately compiled libraries
  (the Rust Reference, on type layout and linkage) **(D)**, and this is the usual way around it.

**L2: each hybrid app builds its own native module.**
- The app's crate links the framework's module (the core, the backend, the Node-API host) into
  one `.node` file that the app ships.
- No C interface and no version agreement between two native parts.
- But every hybrid app carries the renderer. That is most of the roughly 40 MB the framework holds
  besides Node (195 MB in all less Node's 153; `proposals/app-skeleton.md`, section 8, inferred
  and not measured on its own).
- A fix to the renderer reaches a hybrid app only when the app is rebuilt.
- It goes against D203's shared framework for exactly the apps that move furthest towards Rust.

### 7.3 The C functions between them (L1, option B)

Proposed **(C)**. Every payload is protocol JSON (`docs/protocol.md`) or the description's JSON.

| Function | Direction | What it does |
| --- | --- | --- |
| `kit_app_abi() -> u32` | framework → app | the number of this interface; a different one is refused |
| `kit_app_describe() -> *const c_char` | framework → app | the description: components, props, the interface version and the `kit` crate version the library was built with |
| `kit_mount(name, hash, props) -> handle` | framework → app | mount; the root's and slots' ids and the operations come back through the host table |
| `kit_update(handle, props)` | framework → app | new props |
| `kit_event(handle, event)` | framework → app | an event for one of its nodes |
| `kit_flush() -> ops` | framework → app | the pending operations of every instance, taken at the end of the task |
| `kit_unmount(handle)` | framework → app | drop it, run its cleanups |
| host table: `call(handle, handler, args)` | app → framework | call a TSX handler, synchronously |
| host table: `request(json) -> json` | app → framework | the protocol's synchronous reads (`rect`, `scroll`, `value`) |

Option A needs the same functions, called from the interface thread, with `call` turned into an
event.

### 7.4 Versions: what must agree, and how it is checked

1. **The C interface's number**, `kit_app_abi`. The framework refuses another one with a message
   naming both numbers.
2. **The protocol, through the framework's interface version** that `proposals/app-skeleton.md`
   section 5 proposes (`MAJOR.MINOR`, not built). The library carries the version its `kit` crate
   speaks. The framework refuses an older MAJOR or a newer MINOR, as the bundle's would be
   refused. One number serves the bundle and the library.
3. **The bundle and the library agree**: each generated module carries its component's description
   hash. A library that does not hold that hash refuses the mount and names the component. This
   catches a bundle and a library from different builds, which a sandboxed update or a hand copy
   (`docs/making-an-app.md`, "By hand") can produce.
4. **The Rust toolchain:** need not agree (L1). The framework's `rust-toolchain.toml` is the
   framework's.

### 7.5 Developing: hot reload on each side

- **TSX:** unchanged. Vite with React Fast Refresh keeps React's state on an edit. That includes
  TSX that uses a Rust component.
- **Rust, in options A and B (C):**
  1. `kit-app dev` watches the `.rs` files and runs an incremental `cargo build` of the app's
     crate.
  2. It writes the declarations, then loads the new library under a fresh file name: a library
     cannot be unloaded safely while threads or thread-local values may still name it, so the old
     one stays loaded until the window closes, in dev mode only.
  3. Every Rust instance is mounted again with its last props. React's state is kept, because
     React's tree does not change. The Rust components' own state is lost unless its values can
     be carried across, which is later.
  4. An edit that changes a prop's type changes the declaration. The TypeScript checker in the
     editor then marks the TSX that no longer agrees, and the generated module's hash changes, so
     Fast Refresh mounts its users again.
- **Keeping Rust state across an edit:** the spec's Rust interface plans the binary patching that
  the renderer's own tooling uses (spec 13, section 5: edits inside functions in about a second,
  state kept; spec 02, section 10.20: through the Dioxus tool's hot-patching). Whether that works
  for a library loaded into Node is not known **(C)**. Until it is tried, mounting again is the
  plan.
- **Option C:** rebuild the `.wasm`, instantiate it again, mount again. The same steps.

### 7.6 The canvas, checks, the template

- **The canvas** is a host app like any (spec 13, section 8.1). For each folder it shows, it loads
  that folder's library, built by its dev mode, so an entry in a `*.canvas.tsx` file can render
  `<WaveformRow>` over fixed props or fake data like any component. Entries written in Rust
  (`*.canvas.rs`) come with the Rust interface's own canvas support (spec 13, section 8.1: "Rust
  components appear in the canvas through the hybrid mechanism of section 6, once it exists").
- **Checks:**
  - `kit-app check` adds `cargo clippy` of the app's crate and a check that the declarations are
    current (written again and compared).
  - The TypeScript check then covers every TSX caller.
  - The behavior checks need nothing new: the inspect interface sees the Rust component's nodes,
    their `testID`s and roles like any.
  - In the workflow, an app's crate builds on both architectures, as kit's crates do.
- **The structure check** of `kit/docs/component-style.md` reads TSX only. A Rust twin, the
  three sections and the predicate booleans, is a small lint of its own **(C)**.
- **The template:** `kit-react create … --rust` adds `Cargo.toml`, `src/lib.rs` and one Rust
  component that the template's window uses. The template's check then covers the whole path
  (`packages/cli/test/template.sh`).

### 7.7 Shipping: the image and the Flatpak

- **An app of the image** (D203's system apps, `proposals/app-skeleton.md` option (d)): its
  library is built by the BuildStream element that builds its bundle, for the image's
  architecture, against the image's own libraries, and installed beside the bundle under
  `/usr/lib/rouge/apps/<name>`. The image's Rust toolchain is already there for the framework.
- **An installed app** (a Flatpak on the shared framework, D203):
  - Its own Flatpak would carry its bundle, declaration, icon, translations **and its library**,
    built per architecture by `flatpak-builder` with a Rust SDK extension.
  - That changes D203's description of an app's Flatpak for hybrid apps. The coordinator should
    record it if L1 is chosen.
  - The library runs inside the app's sandbox, in the app's process, with the same reach as its
    JavaScript.
- **Option C** changes neither: the `.wasm` is part of the bundle.

## 8. The path to an all-Rust app

The owner expects apps to move to Rust piece by piece. Files and the store are named. How each
option serves the end state:

- **The component does not change on the way.**
  - `waveform_row.rs` is used from TSX now. Later the TSX screen around it is rewritten in Rust and
    calls `waveform_row(WaveformRowProps { … })` as one Rust function calls another.
  - Its `children` become Rust elements, and nothing in its file changes.
  - The generated TypeScript then has no user and is no longer written.
- **What changes is the host.**
  - In a hybrid app, the Rust runtime is driven by the framework's native module, on the thread
    where the app's JavaScript runs (B).
  - In an all-Rust app, the same runtime is driven by the app's own binary. That binary links the
    core and the backend directly and has no Node at all. That is the owner's aim: "so that we
    don't have to ship node outside of flatpak".
- **The order a screen moves in:** leaves first (a row, a cell, a meter). Then a Rust component
  whose children are Rust too. Then a screen, with its controllers in Rust (and its live queries,
  with T392's tooling). Then the window, at which point the app's TSX is gone.
- **Option B serves this directly:** it is already a Rust runtime writing protocol operations
  beside another writer, with no thread of its own.
- **Option A serves it** if all-Rust apps also run their components on the interface thread.
- **Option C serves it least:** the end state is native, so the hybrid phase would have exercised
  a different build.

**What must not be decided now:**
- **Which thread an all-Rust app's components run on**: an app thread of its own (the mirror of
  D76's worker) or the interface thread (the renderer's own model, where rows are never waited
  for). The Rust interface should be written so that its host decides. That is the one design
  constraint this proposal asks of it.
- **A binary encoding of the protocol.** JSON is what both sides speak today, and a change is a
  measured decision of the protocol's own (`docs/protocol.md`).
- **The Rust live-query and schema API:** T392's study.
- **TSX components inside a Rust app** (spec 13 says not planned). Slots keep it possible.
- **Hot patching that keeps Rust state:** to be tried, not promised.

## 9. What others do

Read from official documentation on 2026-12-22, with generic searches only. Each row says what
to take and what does not fit.

| Who | What it does | Take | Does not fit |
| --- | --- | --- | --- |
| React Native, new architecture: Fabric native components and Codegen ([intro](https://reactnative.dev/docs/fabric-native-components-introduction), [codegen](https://reactnative.dev/docs/the-new-architecture/what-is-codegen), [renderer](https://reactnative.dev/architecture/fabric-renderer)) | A spec file in TypeScript or Flow (`<Name>NativeComponent.ts`, `codegenNativeComponent<NativeProps>("Name")`, props typed with `Int32`, `Float`, `WithDefault`, `DirectEventHandler`). Codegen turns it into C++ props, event emitters and shadow nodes on every build: "Mismatch … triggers a build error". The renderer's core is shared C++; layout runs there. | A build error when the two sides disagree; generated code nobody edits; a host component that React reconciles like any other | The source of truth is TypeScript (T3), the wrong way round for a move to Rust; its native components are platform views, not components of a shared retained tree as ours would be |
| uniffi-bindgen-react-native, on UniFFI ([repository](https://github.com/jhugman/uniffi-bindgen-react-native), [UniFFI library mode](https://mozilla.github.io/uniffi-rs/latest/tutorial/foreign_language_bindings.html)) | Rust annotated with UniFFI's macros; TypeScript and JSI C++ generated per namespace from the built library's embedded metadata | T1's exact shape: the description lives in the compiled library and is read from the file, for any architecture | Functions and objects, not components; React Native's bridge, not ours |
| Tauri commands ([calling Rust](https://v2.tauri.app/develop/calling-rust/)) | `#[tauri::command]` functions called from JavaScript with `invoke`; serde for the values; the documentation writes the TypeScript types by hand, and typed bindings come from a third-party crate (tauri-specta) | That serde-shaped values are enough for most props | Typed calls, not components; asynchronous across a process boundary |
| ts-rs ([docs](https://docs.rs/ts-rs/latest/ts_rs/)) | `#[derive(TS)]`; `#[ts(export)]` writes files while `cargo test` runs; follows serde's renames and tagging; `Option<T>` becomes `T \| null` unless marked optional | Describing types through a trait, so the compiler resolves them | Files written by a test run, a step a developer forgets; `null` where we use `undefined` |
| specta ([repository](https://github.com/specta-rs/specta)) | `#[derive(Type)]`, types collected at run time and exported by Rust code; exporters pre-1.0 | Collection from what is linked into the binary | Another dependency to carry for what a small derive of ours does |
| typeshare ([usage](https://1password.github.io/typeshare/usage/annotations.html)) | `#[typeshare]` on types; a separate tool reads the source tree (it depends on a Rust parser, so it reads source; that it never compiles is inferred) | T2's speed: no build | A second reading of Rust (T2's cost) |
| napi-rs ([type generation](https://napi.rs/docs/cli/programmatic-api), [overrides](https://napi.rs/docs/concepts/types-overwrite)) | The macro writes type data to a folder while compiling; `napi build` collects it into `index.d.ts`; `ts_type`, `ts_args_type`, `ts_return_type` override by hand | We already use it (`crates/node-host`); the overrides show where generation needs an escape hatch | Its types describe Node-API functions, not components; writing files from inside a macro is fragile with incremental builds (C) |
| wasm-bindgen and tsify ([CLI](https://wasm-bindgen.github.io/wasm-bindgen/reference/cli.html), [tsify](https://github.com/madonoharu/tsify)) | A `.d.ts` beside the generated JavaScript, from the compiled `.wasm`; tsify adds serde types | Option C's tooling exists and is mature | Only for option C |
| Flutter platform views and Pigeon ([platform views](https://docs.flutter.dev/platform-integration/android/platform-views), [Pigeon](https://pub.dev/packages/pigeon)) | Native views placed in Flutter's scene, with frame-rate costs in some modes; Pigeon generates host code from a Dart schema | That a native view embedded in another toolkit's scene costs frames: our Rust components are not embedded views, they are nodes of the same tree | Schema-first in the other language (T3) |
| Slint for JavaScript ([Node API](https://docs.slint.dev/latest/docs/node/)) | A `.slint` file loaded at run time or imported as a module; properties and callbacks become JavaScript properties; TypeScript declarations come from a separate compiler step (`slint-compiler -f typescript`), and without it "you just lose type checking" | A declaration file per source file, next to it | A separate language for the interface |

TypeScript's `allowArbitraryExtensions` (TypeScript 5.0) makes an import of `./file.rs` read
`file.d.rs.ts` ([tsconfig reference](https://www.typescriptlang.org/tsconfig/#allowArbitraryExtensions)).
TypeScript 7's announcement does not list it among removed options. The prototype ran it with
kit's TypeScript 7.0.2, and the import resolved **(M; section 6.5)**.

## 10. Recommendation (mine)

**Option B, types by T1, native part by L1.** Decide the shape now, and build it when the Rust
interface is started, as the Rust interface's first user.

My reasons:

1. **One pass across the line.** The owner's rule (D70, D76) is that a frame never shows part of
   an update. In B a Rust handler that calls a TSX handler, and the state both sides set, go out
   in one batch. Option A breaks that at exactly the seam a hybrid app is made of. The example's
   scrub shows it in five lines.
2. **No app code on the interface thread.** D76 kept JavaScript off it so that "blocked JS doesn't
   block scrolling". B keeps Rust app code off it on the same terms. Rust code that must run
   there per frame is a separate, smaller feature (`proposals/interface-thread-code.md`, 6.4).
3. **Nothing of the core changes.** B is a second writer of operations, like React. The core, the
   backend and the protocol stay as they are, and the standing rule of spec 13, section 2 holds
   for free: the Rust interface names no renderer, because it speaks only the protocol.
4. **It is the all-Rust runtime already.** The same runtime, with a different host, runs an app
   with no Node.
5. **T1 because the compiler is the only reader of Rust that is always right.** Its one cost, a
   declaration that follows the build rather than the keystroke, is a build the change needs to
   run anyway.
6. **L1 because D203 chose a shared framework.** A hybrid app should add a megabyte or so, not
   carry its own renderer.

What it departs from: spec 13, section 6, which proposes option A ("the component runs in the
core, on the UI thread, with no JavaScript per frame"). It is marked proposed (Q77), and changing
it is the owner's and the coordinator's.

## 11. Questions for the owner

1. **Where does a Rust component of a hybrid app run?**
   - (a) On the app's thread, beside React, sharing its batches: one pass across the line; a Rust
     drag waits for a busy TSX handler as TSX does. *Recommended.*
   - (b) On the interface thread, in the core, as spec 13 section 6 proposes: Rust interactions
     never wait for JavaScript; a call from Rust to TSX lands a frame or more later; app code on
     the thread that draws.
   - (c) As WebAssembly on the app's thread: no native part in the app; no database or files from
     Rust.
2. **Where do the TypeScript types come from?**
   - (a) Generated from the compiled Rust after each build. *Recommended.*
   - (b) Read from the Rust source on save, faster in the editor, a second reader to keep right.
   - (c) Written in TypeScript first, Rust generated from it.
   - (d) Both by hand, with a check.
3. **How does an app's native part ship?**
   - (a) A small library per architecture in the app's package, loaded by the shared framework
     through a few versioned C functions. *Recommended.*
   - (b) Each hybrid app builds and ships its own copy of the framework's native module.
4. **Are the generated declarations committed?**
   - (a) Yes, with a check that they are current: an API change is seen in review, and the
     TypeScript check works without building Rust. *Recommended.*
   - (b) No: written by every build, gitignored.
5. **Where does a hybrid Rust component get its data at first?**
   - (a) From props only. Controllers and live queries stay in TSX until a whole screen moves,
     and `<Fakes>` keeps working on the canvas. *Recommended.*
   - (b) From Rust controllers from the start, with a way to fake them from a TSX canvas entry, and
     the changed-tables notice shared by both languages.
6. **When?**
   - (a) Decide the shape now. Build it when the Rust interface is started, as its first user:
     one leaf component in a real app. *Recommended.*
   - (b) Start the Rust interface now for this, which reverses D203's "no Rust interface track is
     started for it now".
   - (c) Leave the whole question until the Rust interface exists.

## 12. What was verified, and what is conjecture

**Verified in our code (V):** section 3 as a whole, and:
- that batches are one per JavaScript task and applied whole on the interface thread;
- that node ids are the client's;
- that events go through one sink, after the backend's own translation;
- that native element kinds are typed by hand and unchecked;
- that the Rust interface is not started, and what `tiwi!` generates;
- what D203, D76 and spec 13 section 6 say.

**Measured (M):** the prototype of section 6.5. It covers:
- type generation from the compiled declaration;
- the `.rs` import under kit's TypeScript;
- the nine mistakes caught;
- the build and generation times on the remote machine.

**Documented by others (D):** section 9's table and TypeScript's option, each with its link.
Things not found in those sources:
- an official sentence that Rust's ABI is unstable (the Reference's type-layout and linkage pages
  imply it);
- an explicit statement that TypeScript 7 keeps `allowArbitraryExtensions` (the prototype's run
  shows that 7.0.2 has it);
- whether React Native's native components accept React children (its native mounting protocol
  has child views);
- that typeshare never compiles (inferred from its dependencies).

**Conjecture (C):**
- every size of work;
- every cost per update in section 5, none measured, since no bridge is built;
- the library's size;
- the registry through a linker section;
- hot reload by loading a new library and mounting again;
- whether hot patching with state kept works inside Node;
- the proposed Rust interface's names in section 4.1;
- the C functions of section 7.3.
