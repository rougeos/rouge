# 13. The app framework

The framework used to build the desktop shell, the apps we ship, and third-party apps. It runs on our OS first and is meant to reach macOS and Windows (D50). Its working name in the repository is `kit` (Q79).

**Status:** direction decided on 2026-12-15 (D57 to D67). The design below is the orchestrator's proposal for meeting those decisions; each part says whether it is decided, proposed or open. Nothing here is built yet beyond the proofs in [02-desktop-environment.md](02-desktop-environment.md), section 10.

## 1. What is decided

- **We own the developer interface; Rune is the renderer underneath (D58).** Three things are built first: a React renderer, a new Rust interface, and a rich component library. Rune is not exposed and can be replaced, or differ by platform, later. The work targets Rune only for now.
- **Styling is Tiwi-style styled components with Tailwind classes, in TypeScript and in Rust (D57),** with autocomplete and checking inside the class strings.
- **Node runs the React side, for now (D59).**
- **The component library's look starts from a reference app's core components (D60),** with first choices made (D62), and the classic macOS interface guidelines as the reference for how things behave (D63).
- **A canvas app is where prototypes and the design system are reviewed (D61).**
- **Consistency before responsiveness (D70).** Where the framework must choose between a late frame and a frame that does not match the app's state, the frame is late: "I prefer a synchronous design that sometimes slowdows, than an async design where the UI is responsive but can be inconsistent." How far this reaches in the React interface is Q85.
- **The app's JavaScript runs on a worker, and an update reaches the interface in one pass (D76, which supersedes the interface-thread trial D71):** "It's okay if we keep the JS in a worker thread. That's technically what happens in Chrome. Blocked JS doesn't block scrolling for example. We just need to make sure the JS code updated the UI in one pass, and not do async list load or anything like that." The interface thread stays an explicit option per app. **A window whose app is not answering shows its last frame under a loader (D72).**
- **Our look on every platform, for now (D74);** one repository, for now (D73); no web apps as a kind of app, for now (D69 as refined).
- **American spelling in everything a developer writes against** (owner, 2026-12-15: "American spelling."): prop, type, function and class names use `color`, `center`, `onMinimize`. Prose in specs and docs is not affected. A check keeps other spellings out of exported names.
- **Localization is a design goal (D75; the OS's goal is D154):** "make it easy to have localization, to have multiple languages, multiple internationals, formats, and everything." Translated text with plurals, formats that follow the user's region, and right-to-left layout, in both interfaces and from one catalog. Not designed yet (Q86); from now the component library uses start and end in place of left and right, and ships no fixed text.
- **The Rust interface is React-like, for now (D64).** The desktop shell is written in Rust eventually and may be prototyped in TypeScript (D66).
- **Tiwi itself, with a patch we carry, on the TypeScript side; a `tiwi` macro on the Rust side (D65).**
- **Changes to Rune are patches on our own fork (D67).**
- **Accessibility is one pass, for macOS and Linux together, once there are apps (D56 as refined).** macOS compatibility as a whole comes later.
- **Earlier decisions that bind the design:** a React-like experience where data drives the UI (D41) and a SQLite database can drive it directly (D42, [10-reactive-data.md](10-reactive-data.md)); TSX is acceptable, and a Rust macro only where the editor's completion and type checking work inside it (D52); state-of-the-art start-up, memory and speed (D48); agent control, accessibility and rich animation (D51); native text controls and some degree of accessibility on macOS (D53, D56); no GTK (D54).
- **How the owner expects it to be used (D58):** an app often starts in React, for iteration speed, and more of it moves to Rust over time. A hybrid app, sharing components between the two, should be possible.

## 2. The standing rule

**Nothing specific to the renderer appears in what a developer writes.** Every element, style property, event and component in the React and Rust interfaces is defined by us and documented without reference to Rune. A feature Rune has that we cannot describe in our own terms is not exposed. A conformance suite (section 9) states what any renderer must do. This rule is what keeps D58's "we can change renderer" true.

What the rule means in practice, from the sizing of a second renderer (spec 02, section 10.27):

- Props are defined by what they mean, not by a Rune type.
- Behaviour is specified by conformance tests against the protocol, not by looking at what Rune does.
- Tests and agent tools use an inspect protocol of ours, not Rune's inspect socket.
- An `input` stays abstract: a native text field on macOS is a backend's business and does not appear in the protocol.
- Our platform's own protocols are not implemented inside Rune's patched forks of other libraries.

## 3. Layers (proposed)

```
  app code: TSX + Tiwi styling            app code: Rust + styled!
  components (ours)                       components (ours)
  ------------------------------          ------------------------------
  React renderer (reconciler),            Rust component runtime
  in a Node process                       (in the app's own process)
            \                                   /
             operations and events (one protocol)
            ------------------------------------------
            core: the retained tree, styles, events,
            focus, text input state, ids and roles,
            native components (section 6)
            ------------------------------------------
            renderer backend: Rune (now)
            others possible later (Native Shell on macOS, our own)
```

- **The core is ours and renderer-neutral.** It holds the tree of elements that both interfaces build, with our style properties and our events. The React proof's host already has this shape (a retained tree built from protocol operations, turned into Rune elements); the work is to separate the tree from the Rune-specific part.
- **One protocol.** The React renderer sends operations across the Node-API boundary; the Rust interface applies the same operations in process. The proof's protocol (nine operations, eleven events) is the starting point; it gains what the proof lacked (images, rich text, overlays and windows, native components).
- **A backend** turns the core's tree into the renderer's elements and the renderer's input into the core's events. Only this layer names Rune.

## 4. The React interface (decided in outline; the proof exists)

From the proof in section 10.22 of spec 02, made into a product:

- Real React with a custom reconciler; intrinsic elements `view`, `text`, `input`, `scroll`, `image` and a virtual list; `testID`, `role` and `aria-*` props that become our ids, roles and labels.
- The app runs in one Node process (D59): the renderer's event loop on the main thread and the app's JavaScript on a worker, so drawing and animation continue while JavaScript is busy. On Linux a small patch to Rune removes the second JavaScript context (section 10); it is the first patch we carry.
- **Changed again by D76 (2026-12-16):** the worker layout above is the default once more, on every platform, under two conditions from the owner: what the app's code changes reaches the interface in one pass (one React commit is one change to the tree, between two frames), and a list is not filled asynchronously (the React list waits for its rows, the template list's rows are built by the core, data is read synchronously as in spec 10). The trial of D71 was built and measured (below); it stays as an option per app on Linux. With a real window on macOS it did not draw its first frame without a later wake (30.9 s once, none within 12 s twice; the worker model about 100 ms every time), and its hot-update report had a race; neither is being worked on. To do under D76: make the worker the default in the code again, a check that a frame never shows part of a commit, and the measurement of whether a drawn frame can show a typed key before the app's state has it.
- **The trial, D71 (2026-12-15, superseded):** the default becomes the app's JavaScript on the interface thread, the renderer's own thread. On Linux this is the single-context variant, which exists; on macOS Node's event loop has to be driven from the renderer's run loop, which is being built. The worker layout described above stays as an option per app, and is what runs on macOS until then. Under D71 a wait for rows is an ordinary synchronous call.
- **A stuck script (D72):** after a delay to be chosen, the window shows its last drawn frame as a picture under a loader and takes no input until the app answers. When the interface thread itself is stuck the loader has to be drawn by something else: our compositor on our OS (it holds the last buffer, and detects the stall by a ping the app answers from its interface thread), a second thread in the process on macOS if the renderer can present from one. The framework's part (the watchdog, the snapshot, the loader, a check with a handler that blocks) is being built; the compositor's part is a requirement on the shell.
- **The interface-thread trial as built (2026-12-16, before D76; `kit/docs/threads.md`).** A built app ran its JavaScript on the interface thread: the drawing loop runs on the process's main thread and runs Node's event loop from inside it, with a watcher thread that asks for a turn whenever Node has work (timers, I/O, messages). Events reach the app on the same thread, and a list that lacks rows calls the app directly. `--worker` (or `launch({ thread: "worker" })`) gives the earlier layout. Measured on Linux, longest gap between two frames: a 50 ms handler during a fling, 115 ms against 107 ms in a worker; a 500 ms handler, 522 ms against 110 ms; a spinner under a 500 ms handler stops for 520 ms against 24 ms. Typing during a 500 ms handler left the field and the app's state different in 1 of 41 samples against 11 of 47 in a worker (read from the accessibility tree, not from drawn frames, so not yet proof that a drawn frame differed). The mounted-row cap of the React list stays at 200: caps up to 600 cost the same frame work and more memory. **Not yet:** development mode and the canvas still run the app in a worker (hot reload has to be moved); on macOS the model builds and runs off screen and has not been tried with a real window. **The busy state, as built:** a watchdog notices a script that runs past a limit (1 s, proposed) and an inspect request answers while the app is stuck; in the worker layout the framework draws a dimmed layer with a loader that takes all input; on the interface thread nothing can be drawn by the app, so the compositor's part (the standard Wayland ping, the held frame, the loader) is a design note for the shell. Open with the owner: the limit, and whether input during a stall is dropped or delivered afterwards.
- **As built after D76 (2026-12-16; `kit/docs/threads.md`).** The app's JavaScript runs on a worker by default on every platform, built apps, development mode and the canvas alike; the interface thread stays a per-app option (`thread: "interface"`) that works on Linux and did not draw its first frame in a real macOS window. The owner's two conditions are checked on drawn frames:
  - **One pass.** The React renderer sends every commit of one JavaScript task as one batch at the end of the task, and the core applies a batch whole before a frame is drawn. Check `one-pass`: 0 partial frames in 173 while 152 steps were drawn. What is still more than one task, and so not one pass, is listed in the document (a popup that measures and then moves, a list asking for rows).
  - **No asynchronous list load.** Neither list draws a placeholder row that fills in later, also while JavaScript is busy. Check `no-async-load`: 0 blank frames.
  - **Shared styles on the wire (2026-12-16).** Each distinct resolved style crosses to the core once and elements refer to it by id: 709 KB becomes 207 KB for 1,000 controls, bridge time 14.4 to 6.9 ms, memory 88 to 72 MB; mount to first frame barely moves (81 to 78 ms), because the core still turns each element's style into its own after decoding.
  - **Open:** typing can show a key one frame before the app's state has it (Q87); the React list stalls during a fling under a long handler where the template list keeps scrolling (Q88).
- **Live queries stay on the JavaScript side, for now** (owner, 2026-12-15: a query run by the core "introduces a lot of complexity"). A list fed by a live query passes through JavaScript when its data changes; scrolling a template list still does not.
- Vite for development, with React Fast Refresh keeping state (11 to 27 ms per edit in the proof).
- Styling compiled at build time (section 7); live queries on SQLite as a hook (spec 10).
- A small runtime seam stays, so another JavaScript runtime can be added later; only Node is built and tested.
- Known gaps to close: images, rich text, overlays and extra windows, grid layout, the remaining Tailwind families, React DOM-like event semantics where developers expect them, and the extra accessibility group each `view` adds on macOS.
- **Lists must scroll with no blank rows and no lag** (owner, 2026-12-15, after the 10,000-row demo showed blank spaces filling in while scrolling: "For a native Rust framework, I would expect performance that lets us scroll basic lists with 0 performance lag"). The proof's virtual list allows blanks by construction: scrolling runs on the interface thread and never waits for JavaScript, rows arrive from React a commit later, and it renders a fixed 20 rows ahead. By D70 the rule is that a frame never shows a row slot that should have content and does not: the frame waits for its rows, and a dropped frame is accepted where a blank row is not. The work, in this order: measure the gap on an unloaded machine (the time from a new range to its rows drawn, per scroll speed); make row supply synchronous, with rendering ahead by scroll velocity and a larger band of mounted rows to keep the wait rare and short; a policy for a stuck script; and, as the real answer for plain lists, **rows the core builds itself**: the row is described once as a template bound to fields of the data, the data lives on the Rust side (a live query's result, spec 10), and the core instantiates rows at scroll time with no JavaScript involved. In the Rust interface rows are native and this does not arise. The bar for the result: no blank row at any fling speed or scrollbar jump in a plain list, at the display's refresh rate.
- **Lists, as built (2026-12-15; `kit/docs/lists.md`).** Two lists, both with no empty row slot in any presented frame under scripted wheel steps, touchpad flings and far jumps (the `lists` conformance checks). The React list (`<VirtualList>`) is synchronous (D70): a frame that needs rows it lacks waits for JavaScript to supply them, with render-ahead by scroll speed so that waits are rare, at most 200 rows mounted, and a one-second watchdog after which the slots stay empty and a line is logged. Measured on Linux, software painter: a far jump waits a median of 26 ms and 77 ms at worst with the 200-row cap; flings do not wait. The template list (`<TemplateList>`) is the one for plain lists: the row is written once in TSX, the framework turns it into a template bound to fields of the records, and the core builds and recycles rows itself, so scrolling involves no JavaScript and never waits (2 to 5 ms of frame work at the median). A template row is pixel-identical to the same row in React. Rows appear and leave at once in both lists, whatever their classes ask. Not built: a build-time check of templates (errors show at first render), and live queries run by the core. Not measured: per-frame work on the Mac's GPU path, which the off-screen host does not report. Open with the owner: the stuck-script policy and how restricted a template row may be (Q85).

## 5. The Rust interface (decided for now, D64)

Rune's own Rust interface (one state struct for the whole app and a pure view function, with builder methods) is not what we expose: it would tie apps to Rune, it has no component-local state, and a port from React would be a rewrite of the app's state. The proposal:

- **Components are functions that re-run,** as in React: they take props, hold local state, and return elements. The runtime compares the result with the last one and applies operations to the same core tree the React renderer uses.
- **State lives in small copyable handles** (`let count = use_state(|| 0);`), so there are no dependency lists and handlers can capture state without lifetime trouble. A component re-runs when state it read changes.
- **Elements are written with builder methods, not a UI macro,** so the Rust language server's completion and checking work everywhere (D52). Styling is the one macro, `tiwi!` (section 7).
- **The same names as the React interface** (elements, props, events, components, hooks), so a port from TSX to Rust is close to mechanical, for a person or an agent.
- **Hot reload** uses the binary patching that Rune's own tooling uses (edits inside functions land in about a second with state kept, section 10.20); what an edit to state or to a `styled!` string does is to be measured.

Why this and not fine-grained signals where components run once: the owner asked for an experience as close to React as possible (D41) and expects code to move from React to Rust (D58); the same model on both sides makes that move cheap. It costs a comparison of element trees on each update, which Rust does quickly. The owner chose this model for now (D64); a prototype is the next step.

**What Rune's own interface does, for comparison:** one state value for the whole app; one pure function from that state to the elements, re-run after every change; handlers that receive the state and change it; identity kept by keys on elements (focus, scroll offsets, text-field state and running springs attach to keys); no component instances and no local state; memoisation written by hand with an explicit version. Our runtime sits on top of that: it keeps each component's state, re-runs the components whose state changed, and hands Rune the resulting tree.

## 6. Hybrid apps (proposed; Q77)

- **A Rust component can be placed in a React tree.** The app's Rust components are compiled into the app's host (the native module Node loads) and registered by name; the build generates a typed React component for each, from its Rust props. React passes props and children; the component runs in the core, on the UI thread, with no JavaScript per frame.
- **This is also how a port proceeds:** a leaf component is rewritten in Rust and the TSX that used it does not change.
- **The component library follows the same path** (section 8): written first in TSX, with behaviour-heavy primitives in the core; components move to Rust as the Rust interface matures and stay available to React through this mechanism.
- **React components inside a Rust app** are not planned.
- **UI-thread code for gestures and scroll-linked effects** (Q74) uses declarative bindings evaluated in the core, as the proof did; a Rust component is the escape hatch.

## 7. Styling (D57, D65; proof done, spec 02 section 10.29)

- A component is declared once with its classes and its variants: `tiwi.view` with a template string in TypeScript, the `tiwi!` macro with ordinary string literals in Rust. Variants become typed props in TypeScript and real enums and methods in Rust.
- Class strings are resolved when the app is built: to style constants in TypeScript (Tailwind's own engine resolves each class, a table of ours maps the result to our style properties), and to direct calls in Rust (a resolver of ours for the same classes). Nothing parses classes when the app runs. A shared test runs the same classes through both.
- **TypeScript uses Tiwi itself** with a small patch (its class merge becomes a parameter; a new entry point exports its builder), carried until it goes upstream (D65). Our package depends on it and adds the build step.
- **Editor support, as proved:** the Tailwind language server completes inside the class strings in both languages; variants are checked by TypeScript and by the Rust compiler; a small language server of ours flags classes we cannot draw as the developer types. In Rust a class error marks the whole string until a compiler feature is stable.
- **Rules found by the proof:** a variant is resolved together with its component's base classes, since Tailwind ties some classes to others through shared variables; a class that only resets a value needs an explicit unset; both languages must treat an undrawable class the same way (an error).
- The vocabulary is Tailwind's where our style properties can express it, plus additions of ours for what Tailwind lacks (springs, enter and exit transitions, shared-element transitions). A class we cannot draw is an error at build time, and should be flagged in the editor.
- Colours, spacing, type and motion come from one theme, the design tokens of section 8, with light and dark values resolved in the core.
- **Measured against the reference look** (`kit/design/gaps.md`): of 272 distinct class strings in its generic components, 174 map today, 21 need only a table entry for something the renderer has, 33 need a new feature, and 42 rely on CSS selectors or the cascade and must be re-expressed (as a variant, a paint state or a core primitive). Eleven additions cover 77 of the 98 that do not map; the largest are component states as paint states (open, checked, highlighted, selected), text and icon colour that changes on hover, window-relative and percentage sizes, icon size set by the parent, scroll-element properties, overlay layers, and text-field properties.
- **Compiler defects found by that check, to fix before components are built:** `100vw` read as 100 px; `inset-x-0` losing its right edge; a bezier with overshoot turned into a spring without bounce; two-part shadows keeping one part; `focus-visible` and `focus-within` both treated as focus. A class the compiler cannot express exactly must be a build error, never a silent approximation.

## 8. The component library (D60)

- **Source of the look:** the reference app's core components and its theme. Taken: the look, and the generic components. Not taken: its name, its code, its product-specific components.
- **Build order** (from `kit/design/components.md`): row, column, text and icon; button and icon button; tooltip and shortcut hint; text input and text area; switch; the shared popup surface, then popover, menu and select; dialog; then the rest.
- **First set,** from the reference's inventory: button and icon button, text input and text area, switch, select, menu and dropdown surface, popover, dialog, tooltip, collapsible, text link, banner and card, empty state, keyboard-shortcut hint, file drop zone, image preview. To follow: checkbox, radio, slider, tabs, list and table, scroll area, toast, progress, segmented control, date and time, and the desktop pieces (window frame, sidebar, toolbar).
- **Built so far (2026-12-16),** each with canvas entries in light and dark and snapshots checked at scale 1 and 2, the interactive ones also with behaviour checks driven by real input: button and icon button, checkbox, radio group, switch, segmented control, text input and text area, select, menu with submenus and context menu, popover, tooltip, dialog, slider, the keyboard-shortcut hint, the window frame (without window management), the icon set, and the sidebar (a source list on the template list: sections, disclosure, keyboard as an outline view, 2,000 rows with no JavaScript per row; Q92), the toolbar (groups, a title with a subtitle, flexible space; Q93), the search field, and the list and table (selection, extension and toggling by the rules measured on AppKit's table view, sortable headers where the app sorts and the table shows the direction, 10,000 rows with no JavaScript per row; Q94). Not built: column resizing and reordering, which need column widths and order that can change after a row template is captured. In progress: the three prototypes (a file explorer, a messaging app, a desktop shell) in `kit/apps/prototypes`. Core primitives added for them, named by meaning: range controls (a value with bounds and a step, an adjust event and a track event), a pointer event for following the pointer over an element (the submenu's safe triangle), an `inactive:` style variant that follows the platform's window activation without a JavaScript render, template rows that bind their selected and expanded states to record fields, an expanded state with three values (cannot expand, collapsed, expanded), tabular digits (`tabular-nums`) through the renderer's font features, the modifiers held during a press (for Shift- and Command-click), a sort direction on a column header, and a list's or table's statement that several rows may be selected. Planned, not built: a `windowDrag` prop, by which a press and drag on an element (a toolbar's empty area, a title bar) moves the window and a double press zooms it, mapped by the backend to the platform's move request; it waits for window management, which is previewed inside the canvas for now. Submenu timings, the slider's keys, the caret and the scroll bar are measured on macOS in the test VM; where a look is ours and not measured, the entry's note says so. Icons at a 1× display are drawn as macOS draws its own symbols, unfitted (`kit/docs/icons-at-1x.md`; Q91).
- **First choices (D62):** Inter for the interface and Fira Code without ligatures for code; a warm yellow accent, configurable by the user; the primary text button monochrome and the primary icon button accented; a short fade for menus and tooltips and a little more motion for dialogs; a select that opens below its trigger, with the macOS placement built as well for comparison; no visual change on hover for controls, to be judged in use; curvature-continuous corners, which the renderer must support; our own window frame, in the manner of the macOS one, with the three window controls at the top left in the accent colour at decreasing brightness. The icon set is Lucide with filled twins and overrides we draw ourselves, for now, and it ships with the framework as a package of its own for every developer (D68).
- **How things behave (D63):** the core of Apple's interface guidelines for macOS from before the Liquid Glass redesign is the reference; usability before effect.
- **The design language is written down** in [`kit/design/`](../kit/design/README.md): the character of the look, the tokens (`theme.css`, in Tailwind's theme form, read by both the compiler and the editor extension), each component's anatomy, states and behaviour, the inventory, and the measured gaps. It is a first version for the owner to review in the canvas.
- **Design tokens** come first: colours in light and dark, type scale, spacing, radii, shadows, blur, durations and easing or spring values.
- **Where behaviour lives:** focus scopes, popups and their positioning, dismissal, text editing, scrolling and virtualisation are core primitives, so both interfaces and every component get the same behaviour, accessibility and agent interface.
- **The canvas (8.1)** shows every component in every variant and state, in light and dark; it is how the owner reviews the look, and its snapshots are part of the tests.

### 8.1 The canvas (D61)

A simple host app, built with the framework itself, that displays arbitrary components with fake data and hot reload. It is where prototypes and the design system are reviewed with the owner before full apps are built. Proposed shape:

- **Entries are files next to the code.** A file named `*.canvas.tsx` exports named entries; each entry is a component rendered with fixed props and fake data. An entry can be one control in one state, a grid of every variant, or a whole prototype screen. The canvas finds the files of any folder it is pointed at, so a prototype of an app lives in that app's folder and not in the framework.
- **The window:** a list of entries grouped by folder, and the stage where the selected entry is shown. Stage controls: light or dark, the stage's size (presets for a small window, a large one, a panel), its background, and scale. Later: controls to change an entry's props by hand.
- **Fake data:** helpers that give an entry what an app would give it: a throwaway SQLite database filled from a fixture, so live queries work as in an app (spec 10); fake time; delayed and failing requests, so loading and error states can be seen.
- **Hot reload:** an edit to a component, its styling or an entry shows in place with state kept, as in any app on the framework.
- **Snapshots:** one command renders every entry to images in light and dark without a visible window. The images are how agents review their own work, how a change is shown to the owner when they are away, and what the tests compare.
- **Where it runs:** on Linux. The owner views it in a Linux virtual machine on their own computer (D61: it does not need to run on macOS); agents run it headless in the build machines. The canvas therefore comes with one command that starts it in the VM and shows its window on the host's screen, and it must pick up edits made to the source files on the host. A native macOS run comes with the macOS step.
- **Rust components** appear in the canvas through the hybrid mechanism of section 6, once it exists.
- **Window management is previewed inside the canvas,** "like if it was a little VM" (owner, 2026-12-15): an entry is a simulated desktop, drawn by us inside the stage, with our own window frames and controls, windows that move, resize, stack and take focus, and the shell around them. The canvas's own window, on macOS or in the VM, is only a container. This is where the window frame (D62) and the shell prototype are reviewed before the compositor exists; the frame and the shell's pieces are ordinary components, so the real shell reuses them.
- **The canvas has a built-in interface for agents** (owner, 2026-12-15: "make sure you have a built in API in the canvas so that agents can easy screenshot any part and easily adjust things when they don't look right"). A canvas session stays up, headless or the one on screen, and one client command looks at any part of any entry (an element, a cell of a variants grid, a rectangle; magnified, with overlays; light and dark), measures it (bounds, resolved style, ink bounds and optical offsets, gaps and shared baselines between elements), compares it (pixel differences against a baseline), and tries a change (a temporary style override, or a source edit applied by hot reload) before looking again. Pictures come from our renderer through the inspect interface, never from the screen. Being built; the agent's guide will be `kit/apps/canvas/AGENTS.md`.
- **The agent interface, as built (2026-12-15; `kit/apps/canvas/AGENTS.md`, `kit/docs/canvas-control.md`).** A headless canvas that stays up with hot reload (`kit-canvas start`), or the open one; requests for a picture of any element, grid cell or rectangle at any zoom with a pixel grid, bounds and optical offsets as numbers, temporary style overrides, forced states (one mechanism in the core, shared with the components' own previews), and the source line that produced an element. Requests that change what the open canvas shows are refused unless they say `live`. A `health` request lists every entry file that failed to load; the launch scripts call it and fail loudly, and a clean install followed by a snapshot of every folder is a conformance check (a lock file that missed two packages once left every component entry unloadable on a clean install while every test passed).
- **In the VM (2026-12-15):** the canvas runs at Retina density (one guest pixel per display pixel, scale 2) with the display following the UTM window, natural scrolling on by default, and zoom on Control with the wheel, on the keyboard and from presets (25 to 800%). The framework has a `zoom` event (`onZoom`) for pinch gestures; the VM passes no pinch and only whole wheel steps, so trackpad feel cannot be judged there. Colours in the VM are exact when read inside the guest; UTM's own screen capture applies the sRGB curve twice. GPU drawing in the VM: OpenGL works; Vulkan works with a small patch to the graphics library (`kit/patches/rune/proposed/`, not applied to our fork); neither is faster than CPU drawing there (60 fps at 5120x2740 on the spinner, 58 to 60 scrolling), so the VM stays on the CPU painter and GPU frame rates are judged natively or on real hardware.
- **Prototypes to lay out there** after the core components, at the owner's request: a basic desktop shell, a file-explorer app, and a messaging app. They are prototypes with fake data, written in TypeScript (D66), to align on the design before full apps are built.
- **How the owner runs it:** in a Linux VM with graphics acceleration on their computer (the existing UTM machine), driven over SSH, with its window on their screen.
- **A second way, natively on macOS (D61 as refined):** the same canvas in a macOS window in pure renderer mode, with nothing of AppKit inside the window: the renderer's own controls, text fields, fonts and scrolling physics, as on Linux; the platform supplies the window, the Metal surface and raw input. It exists because the VM has no working GPU path and passes a trackpad through as a mouse. It is a preview tool, not macOS support for apps. Built 2026-12-15: `kit/apps/canvas/dev/open-mac` builds what is stale and opens it (the Metal painter by default, the display's Retina scale, hot reload in place on the checkout); toolchains, caches and state stay under the gitignored `build/`. What a backend takes from the platform is a setting in the core (`PlatformBehaviour`: scrolling, text, menus; each `own` or `platform`), so the same switch later gives a real macOS app the platform's behaviour. What the preview cannot tell about our OS: window management (previewed as a simulated desktop inside the stage), font fallback for glyphs outside our fonts, pointer acceleration and colour management.

## 9. Tests and conformance

- A conformance suite drives a small set of apps through the protocol and checks the tree, the accessibility tree and screenshots. Any renderer backend must pass it.
- The two class resolvers are compared on one list of classes.
- Each component has checks for keyboard use and for its accessibility roles and actions.
- Measurements from the proofs (memory, start-up, a one-row change, typing) are kept as tracked benchmarks.
- A second, partial renderer exists on branch `spike/own-host` (spec 02, section 10.27). It is the fallback's starting point and a check that the protocol does not assume Rune: the React demo ran on it unchanged.

## 10. Rune as a dependency

- Pinned by commit. Rune has no releases; we move the pin deliberately.
- Patches we carry are commits on a branch of our own fork (`rougeos/rune`), rebased on upstream from time to time (D67); the framework depends on that branch at a pinned commit, and `kit/patches/rune/` keeps a note of what each patch is for. Known needs: the Linux threading change (7 lines, measured in section 10.24); on macOS, the order of hosted native views in the accessibility tree, positions in virtual lists, and bounce scrolling that matches AppKit (section 10.23).
- Found on macOS with a visible window (spec 02, section 10.28), each to be fixed in Rune or worked around in our backend before the framework is offered on macOS:
  - text: Japanese input commits nothing; Return adds no line break in a multi-line field; word and line movement is wrong with a selection; press-and-hold accents repeat the letter; the right-click menu lacks the system's items; undo in a hosted AppKit field;
  - accessibility: the slider's role and its value set from outside; a virtual list that traps VoiceOver on its first row; hosted AppKit controls read without a name; Tab not moving focus when Full Keyboard Access is off; activating a checkbox through VoiceOver in the React layer (ours);
  - scrolling: coasting 1.6 times as far as AppKit, and no end bounce that matches it.
- **Scrolling physics (done 2026-12-15; design rule in `kit/design/README.md`).** The renderer's own physics were looser than macOS (the owner: "Bounce scroll is a little too loose. Let's make sure we match macOS as much as possible"). Our fork now makes them tunable (edge resistance, the return to the edge, the velocity carried into a bounce, momentum decay) with two presets, and the framework's default is the one fitted to AppKit; the renderer's original feel remains selectable. How the values were found: the model and its constants from WebKit's open-source rubber-band code for macOS (BSD licence, written to match AppKit), then each checked against traces recorded from a real AppKit scroll view in the macOS test VM under scripted gestures. Nothing was taken from platform binaries.

  | Measure | Before | After | AppKit |
  | --- | --- | --- | --- |
  | Stretch for a 240 pt pull past the edge (pt) | 92 | 17 | 17 |
  | Bounce peak per unit of edge speed (ms) | 28 to 31 | 10.0 to 11.2 | 10.8 to 12.1 |
  | Travel after a 3000 pt/s flick (pt) | 1534 | 816 | 812 |

  Not fitted yet: the hand-off from a finger to momentum on a real trackpad, which only the owner's hands can judge (the canvas on the Mac is where).
- **Scrolling against AppKit (2026-12-16; `kit/docs/scrolling.md`).** The owner: "Scrolling still feels off. We need to get that 100% right." "Right" is measured on drawn frames against a real AppKit scroll view fed the same gestures in the macOS test VM, and kept as replay fixtures (`kit/tests/data/scroll`, check `scroll-replay`, 0.5 pt per frame after lift-off).
  - **Three trackpad modes** (`request({op: "scrolling", mode})`): `own`, the default, our physics for the glide and the edges; `system-glide`, the platform's momentum for the glide with our stretch and return at the ends (macOS); `platform`, the platform's momentum throughout, which stops dead at the ends. The canvas entry "Scrolling: compare" shows the three side by side. Which is the default on macOS is the owner's to pick from that entry.
  - **Matches AppKit:** drags, tiny moves, horizontal lists, the stretch past an end (17.8 pt against 17) and the return, a grab during the bounce, a diagonal swipe over a list that scrolls one way (nothing moves), and the mouse wheel on macOS (10 pt a line, shown at once; Linux keeps the renderer's eased 120 pt until the wheel is designed with our compositor). Event to frame: 3 to 13 ms against AppKit's 19 to 87 ms.
  - **Not matched:** the glide of `own`. The VM has no trackpad, its momentum is scripted, and AppKit glides 1.5 to 2 times what it is sent there; a recording of the owner's trackpad (`KIT_SCROLL_RECORD`) is what the glide will be fitted to.
  - **Deliberately ours, pending the owner:** a vertical drag over a horizontal inner list scrolls the outer list; in AppKit nothing moves.
  - **The overlay scroll bar:** every scrolling element draws one by default (the React list, the template list and a scroll area, on either axis); `scrollBar={false}` turns it off for one element. It is built to the numbers measured on AppKit's overlay scroller: a 6 pt knob 3 pt from the edge, its length the visible share floored to a whole point, shown at once on the first scroll event and never by the pointer alone, widening to 11 pt with a faint track under the pointer. It holds, then fades over 0.24 s: 0.55 s after a scroll, counted from when the fingers lift; 0.70 s after a glide stops; 0.80 s after the pointer leaves it. The knob can be dragged; a click in the track pages by the viewport less 10 pt on a short glide and repeats while held until the knob reaches the pointer. The numbers are theme tokens (`--scroll-bar-*` in `kit/design/theme.css`). Known differences from AppKit, recorded in `kit/docs/scrolling.md`: AppKit's repeats speed up the longer the track is held and ours keep a steady rate; AppKit keeps the knob clear of the window's rounded bottom corner when a list reaches the window's edge, which belongs with our window frame and is not built.
  - **Scrolling does no JavaScript work** (check `canvas.sidebar-scroll`: no event reaches the app's thread and no batch comes back while a list moves under a resting pointer).
- **The text caret (2026-12-16; `kit/docs/caret.md`, `kit/design/README.md`).** The owner: "can we match the macOS cursor: rounded + fade in and out." As measured on macOS: 2 pt wide, the whole line box tall, fully round ends; solid for 0.65 s after any key, click or arrow, then once a second a fade out in four held steps, a hidden time and a fade in the same way; hidden while text is selected or the window is not key. The numbers are theme tokens (`--caret-*`); the renderer gained a blink cycle and a caret height for it (our fork). Open, the owner's: the colour (macOS uses the accent, ours the text colour), and the 250 ms fade-in on focus that macOS has and the no-entrance-animation rule leaves out.
- We make no requests to Rune's maintainers for now (D67).
- Curvature-continuous corners (D62): a per-element styling choice (`corner-continuous`), not the default for every app; our components all use it (owner, 2026-12-15). Rune has a per-element switch, but its curve is not the reference's: it passes through the same 45° point as a circular arc, where the reference's curve (a superellipse, with the radius enlarged by a quarter so it reads the same size) sits tighter, and its pills flatten at the ends. The curve is being changed on our fork. On macOS the renderer's GPU path uses precompiled Metal shaders, so a shader change there needs Apple's Metal compiler (Xcode and its Metal Toolchain component) to regenerate them.
- The fork's branch is `patched`. The patched checkout, when one is made locally, must stay out of our Cargo workspace. The pin on 2026-12-16 is tag `pin-2026-12-16b`; each patch we carry is described in `kit/patches/rune/README.md`. The renderer's own unit tests cannot be compiled on our build machines (they run out of memory), so the tests that come with our patches are type-checked only and the behaviour is checked from the framework's side.

## 11. Repository layout

```
kit/
  crates/core           the retained tree, protocol, styles, events
  crates/backend-rune   the Rune backend
  crates/node-host      the native module Node loads
  crates/kit            the Rust interface
  crates/kit-macros     the tiwi! macro
  packages/react        the React renderer; its node/ folder holds the launcher (kit-react start, dev, build), dev mode and the bundler
  packages/style        Tiwi (patched), our entry for it, and the build-time compiler
  packages/components   the component library
  packages/icons        the icon set shipped to developers: Lucide's outlines, our filled twins, our overrides (D68)
  packages/live-query   SQLite live queries
  apps/canvas           the canvas (section 8.1)
  apps/demo             the demo app the conformance tests drive
  docs/                 the protocol and the core and backend boundary
  design/               tokens and the design language
  tests/                conformance, benchmarks, the test session and its tools
  patches/rune/         a note for each patch we carry on our Rune fork
```

In the OS image the framework is a BuildStream element like everything else of ours.

## 12. Order of work

1. **Skeleton (done 2026-12-15):** the proof's code moved into this layout, the core separated from the Rune backend, the demo running on it, headless checks in place. 25 unit tests of the core run with no display; 16 conformance checks drive the demo through our own inspect interface and give the proof's figures; start-up, memory and hot reload are unchanged from the proof. The core names no renderer and depends only on serde. Still on the renderer's side, each with a note in `kit/docs/backend.md`: the element tree and layout, the accessibility tree, frame counting, snapshots, the light or dark signal. The inspect interface still lacks text input and scrolling by id, an appearance switch and counters; the tests use compositor tools for those.
2. **Design language (done 2026-12-15, first version):** tokens and the component inventory written down from the reference; first choices made (D62).
3. **Styling (done 2026-12-15):** the Tiwi form is the standard way to style in TypeScript (`tiwi.view`, `tiwi.text`, `tiwi(Base)`, typed variants); the `tiwi!` macro and a class resolver in Rust produce the core's own style type; the five compiler defects are fixed and every class we cannot draw exactly is a build error in both languages; one theme file (`kit/design/theme.css`) feeds both resolvers. The two resolvers agree on 542 of 542 test lines and on 24,807 of the 24,830 classes Tailwind lists (the 23 left are classes TypeScript accepts as doing nothing and Rust rejects). New vocabulary: component states as variants (`open:`, `checked:`, `selected:`, `highlighted:`, `invalid:`, `disabled:`), window-relative units, right and bottom insets, `corner-continuous`, several shadows on one element, per-side and dashed borders, `loop-*`. Tiwi is carried as a vendored copy of 4.0.0 with our patch as a file, because its npm package ships only compiled bundles. Still errors and needed by the first components: `focus-within:`, `placeholder:` and caret colour, overlay layers, translation by a share of the element's own size, `transition-colors` and `transition-opacity`, ease-in curves (a transition settles like a spring and cannot end at speed), delays, underline. The React renderer does not yet forward the expanded, selected, highlighted and invalid states, so those variants resolve but do not switch on. In Rust, a component can be extended only within its own crate, and a class error names the character position in the message because stable Rust cannot point inside a string literal.
4. **The canvas (D61; first version done 2026-12-15),** shown to the owner from a Linux VM and run headless by agents. `kit/apps/canvas/dev/open` on the owner's computer starts it full screen in the accelerated VM and copies each saved file into the guest (60 to 150 ms from save to the change on screen); `kit-canvas snapshot` renders every entry in light and dark with no window (18 entries in about 8 s). First entries: the design tokens, the type specimen, motion, the demo's pieces, the fake-data helpers. In that VM the renderer's GPU paths fail (Vulkan loses the device, OpenGL panics in the graphics library), so the canvas paints on the CPU and the compositor presents on the GPU; a spinner holds 60 frames per second. **Changes made by the app's own code animate (done 2026-12-15).** The renderer animates only changes caused by input in the window and treated the app's batches as coming from outside, so springs and transitions triggered by state did not play. Now the React layer marks a batch as animated, and the core plans motion per element: an element moves only when it asks for motion (a transition, a spring, an enter or an exit) and lands at once otherwise; `instantly()` opts a change out. Ease-in and linear curves are accepted on enter and exit, where the renderer draws them exactly, and are a build error elsewhere. A `drawn` request in the inspect interface reports per-frame drawn bounds, opacity and scale, and conformance checks use it: among them, that a pressed control never moves or changes size (the design rule: a press changes the fill only). Not yet checked: a pointer click through the VM's window, and folders outside `kit/`.
5. **Components:** the first set and the window frame, reviewed with the owner in the canvas; then the three app prototypes of section 8.1.
6. **The Rust interface:** a prototype of section 5 with `tiwi!`.
7. **Hybrid:** a Rust component in a React tree.
8. **macOS:** the build, native text fields, the accessibility and scrolling work of section 10.
9. **What the proof lacked:** overlays and windows, images, rich text.
10. **Long term: the web view and the browser (D69, section 14),** after the framework builds on macOS and Windows.

## 13. Open

- Q84: how Chromium is embedded as the web view. Q85: what remains of it, how restricted a template row may be. Q86: how localization is done (D75). Q77: hybrid apps. Q79: the name (`kit` for now; a rename is expected). Q76: the remaining details of D57. Q74: UI-thread code.
- Not designed: packaging an app (a Node app as a Flatpak, spec 03), the debugger and developer tools, and the accessibility pass (D56).

## 14. The web view and the browser (D69; long term)

**Decided:** the framework ships a web view component backed by Chromium, the same engine on every platform, and we build a browser on it, in the manner of Arc, for our OS, macOS and Windows.

**What a developer writes** (to be designed): a `WebView` element in both interfaces, placed and sized by our layout like any other, with navigation, events, script messaging, permissions and a profile it belongs to. Nothing about Chromium's own interfaces appears in it, by the rule of section 2, so the embedding can change.

**What the renderer gives today** (read from its source at our pin):

- No web view of its own.
- A native view owned by the app can be placed in the layout. On macOS and Windows this is complete: position, clipping, corner radius, opacity and focus follow our layout, popups above it are cut out of it, and a second placement puts the native view under our canvas with a hole punched through, so our interface draws over it. On Linux it is an X11 child window, or a Wayland subsurface that works only for content drawn on the app's own Wayland connection and is hidden whenever partly clipped or covered.
- No way to show frames produced by another process as a texture in our own scene.

**Ways to embed Chromium** (Q84; none tested):

1. **Off-screen rendering into a shared texture,** through the Chromium Embedded Framework: Chromium draws the page in its GPU process and hands us a texture; our renderer composites it as an ordinary element, so clipping, rounded corners, overlays, transforms and animation all work everywhere. We forward input, text input, accessibility and drag and drop. Needs a new element in the renderer for external textures (a patch on our fork).
2. **A native child view** hosted in our layout: the least work on macOS and Windows, where the renderer's hosting is complete. Weak on Wayland as the renderer stands.
3. **On our OS, stitched by our compositor:** Chromium draws its own Wayland surface in its own process, and our compositor places it inside the app's window under a protocol of ours. No texture copies and full process isolation, and it is the natural partner of a Chromium shared by the whole system (Q83). It exists only on our OS, so macOS and Windows still need 1 or 2.
4. **Our own embedding of Chromium's content layer,** as the large Chromium-based browsers do. The most control and by far the most work; a fork to carry.

**Chosen by the owner (D69, refined): way 1,** off-screen rendering into a texture composited by our renderer, on every platform. Way 3 stays a possible fast path on our OS later. And, the same day: "If CEF is not an option for what we want, we'll do option 4. I want no compromise in user experience." So the output is always a texture in our scene; what produces it is the Embedded Framework if it can meet the requirements below, and our own embedding of Chromium if it cannot.

**What the desk study found** (`desktop/web-runtime-eval/README.md`, addendum; each claim there is marked verified with its source, or inference):

- **The stock Embedded Framework cannot give off-screen rendering and Chrome's extension support together.** Off-screen views run only in its reduced mode; extensions, the developer tools' own windows and Chrome's browser interface exist only in its Chrome mode, which requires the framework's own windows. Verified from its documentation. One thing is untested: whether an extension installed through a hidden Chrome-mode window still acts on an off-screen view of the same profile.
- **Shared-texture output exists** on all three platforms (a D3D11 handle, an IOSurface, a dmabuf), proven on Windows and macOS and less so on Linux; one GPU copy per frame; an existing Rust binding already imports these textures into the graphics library our renderer uses.
- **The embedder forwards** pointer, keyboard and focus, input-method composition, drag and drop, and draws page popups (such as a select's list) from a second texture; it receives the page's accessibility tree and must expose it itself.
- **Protected media:** Netflix serves every Linux browser 1080p at most. 4K on Windows needs a hardware-secured path that Chromium presents as a system surface outside its compositor, so it cannot arrive as a texture (inference from that design). On macOS no Chromium browser gets more than 1080p. On Windows and macOS the build must be signed for Widevine: a paid certification or an agreement with Widevine's owner. Linux needs no signing.
- **Our own embedding** is what the nearest precedents did: one recent Chromium-based browser runs Chromium's browser process as a separate host driven over its internal messaging, with its own interface outside; the Arc browser has an in-house layer over Chromium whose details are not public. It means building on Chromium's `chrome/` layer (extensions, the Web Store flow and the media module's updater live there), taking each view's compositor output as a texture, replacing the pieces of Chrome's own interface we need, and carrying a patch set across every release. Others report one to two weeks per upgrade on the eight-week branch, and "at least two full teams" to follow every release.

**The browser** needs more than a view. The owner's split (D69, refined):

| Feature | From the engine | Written by us |
| --- | --- | --- |
| Extensions | Chromium's own extension support | The interface around them |
| Profiles | Isolated storage per profile | Profiles themselves |
| Downloads | The download itself, if the embedding offers it | The interface |
| Protected media | Full compatibility with Netflix | |
| Sync | | All of it |
| Developer tools | The Chrome developer tools | |

**Decided (D69, third refinement):** the browser is built on our own embedding of Chromium ("I'm fine with option 4"); the untested workaround in the Embedded Framework is not pursued. The web view for ordinary apps (a sign-in page, documentation) needs none of the browser's extras; whether it uses the same embedding or the Embedded Framework is open. Protected media is set aside for now by the owner.

**The first proof (started 2026-12-15):** the part every path shares, frames from Chromium drawn by our renderer as an element of our own scene: a new element in the renderer for a texture produced by another process, a `WebView` element in the framework over it, with clipping, rounded corners, our interface drawn above it, resizing and input passed across; measured for latency and the cost of the per-frame copy, and for what each further view costs in memory and start-up. The Embedded Framework's off-screen mode stands in as the source of frames, since it hands over the same kind of shared texture that our own embedding will.

**What the first proof found (2026-12-15, macOS; `kit/docs/web-view.md`).** The path works: Chromium draws a page in its own processes, our renderer shows those frames as an ordinary element of our scene, and input goes back to the page. Checked from the renderer's own pictures with input injected through our code path, in the macOS test VM.

- **A `surface` element, not a web element.** The core has a new element kind for frames produced by someone else; the web view is one user of it, and video or another app's window could be others. Nothing in its interface names Chromium or the renderer. The engine sits behind an interface of ours (`kit-web`); the crate that names the Embedded Framework (`kit-web-cef`) is the replaceable stand-in for our own embedding.
- **No new element was needed in the renderer.** Its existing shared-surface path (the one its video player uses) already imports a shared texture with no copy and honours clip, radius, continuous corners, opacity, transforms and elements drawn above. The one renderer change is small: frames can be declared premultiplied, as a browser's are; without it every translucent pixel was darkened twice. With it a colour chart page matches the browser's own compositing to within one level in 255.
- **What works:** pages inside a rounded, clipped panel; our popover above the page; two views side by side; a page's own list popup delivered as a second texture and drawn as our overlay; a spring animating a view's size, opacity and scale; typing, clicks, the page's cursor, wheel and Tab inside the page.
- **Resize policy:** one texel per device pixel, anchored top left, never stretched; during a resize the last frame holds still until a frame of the new size arrives.

| Measure (VM, engine at 60 frames per second) | Result |
| --- | --- |
| Cost of handing a frame to our renderer, no copy (ms) | 0.07 median, 0.11 at the 95th percentile |
| The same with a forced GPU copy (ms) | 3.1 median, 3.8 at the 95th percentile |
| Pointer move to a frame with the hover change (ms) | 6.7 median, 11 at the 95th percentile |
| Key to a frame with the character (ms) | 7 to 8 median |
| Wheel to a frame after the page scrolled (ms) | 5 to 8 median |
| Continuous resize: a frame of the exact new width after (ms) | 58 to 68 median |
| Engine start-up (ms) | 70 to 85 |
| First frame: first view, second view, each further small page (ms) | 160 to 280, 90 to 110, 27 to 45 |
| Memory, small pages: 2, 3, 6, 11 views (MiB, all processes) | 372, 409, 518, 701 |
| Memory, heavy pages: 2, 3, 6, 11 views (MiB, all processes) | 397, 568, 1028, 1782 |
| Size of the engine to ship, macOS arm64 (MB) | 346 |

- **Not measured:** the time from the engine's frame to the display (the VM's screen was locked, and a locked window presents nothing), so every latency above stops at the hand-over to our renderer; the comparison with an ordinary Chromium window; input latency with real input events.
- **Not done: Linux.** The adapter's Linux branch has never been compiled and the backend's dmabuf import is a stub. It needs a machine with a real GPU.
- **What the stand-in engine did not give us, and our own embedding must:** explicit ownership of frame buffers (it sometimes reuses one we still hold, so 1 or 2 frames in about 300 take a copy); frames paced by our display (its default is 30 per second, unrelated to ours); the page's accessibility tree; focus moving between the page and our Tab order (Tab never leaves the page); input methods (untested).
- **Two constraints found on macOS:** the engine's work must run between the window toolkit's events, not inside its handlers (inside, drawing froze); and Chromium aborts about a second after start when the host process is the official Node binary, which is signed with the hardened runtime by another team (cause unknown; an ad-hoc-signed copy works, and a shipped app is its own signed bundle, so this is a development matter the launcher must handle).

**Where "no compromise" meets a limit we do not control:** 4K from Netflix. On Linux no browser gets it; on Windows it would need the protected video shown as a system overlay above our window, outside our scene, for that one element; on macOS only Safari gets it. This is the same question as Q143 (D145).

**Costs** are in D69: an engine to build from source in the image, to update every few weeks, and to ship inside the framework on the other platforms.

