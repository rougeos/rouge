# Rune on macOS: native build, hosted AppKit fields and controls, accessibility

The Rune demo from the Linux proof (`desktop/kit-spike-rune` on `spike/kit-rune`) built and run
natively on an Apple Silicon Mac (Apple M5, 10 GPU cores, 32 GB, macOS 27), with real AppKit text
fields and controls hosted inside the Rune window, and a look at what macOS accessibility sees.
The React and Tailwind layer (`spike/react-rune`) was also run here: see [react/README.md](react/README.md).

Rune revision `2276b3dec29c5a7b4e03c38ee813e25e446d3348` (the same as the Linux proof), Rust 1.99.1.
Nothing in Rune was changed.

## Verdict

- **Rune runs well on macOS.** Rune's own smallest example and our demo built without a single
  change to Rune. Our demo needed one change: the database file watcher, which used inotify and
  now uses kqueue. Both draw with Rune's own Metal backend on the M5. First frame comes after
  about 100 ms of CPU. Idle costs nothing: 0 % CPU and 0 to 0.3 wake-ups per second. The
  minimal app's footprint is 49 to 57 MB and the task list's 67 to 71 MB. The frame-rate numbers
  under animation could not be taken; see "Real-GPU numbers".
- **Hosted AppKit text fields meet D53's requirement**, which is real system text controls on
  the Mac, at a modest cost:
  - Mechanics: `El::native_view` places a real `NSTextField`, `NSSecureTextField` or `NSTextView`
    in the Rune layout, with clipping, rounded corners and z-order handled by Rune. Text and
    selection flow both ways through about 130 lines of bridge code. Return submits, Tab and
    Shift-Tab cross between Rune and AppKit fields, and AppKit's own accessibility element is
    exposed for each field.
  - Cost: three hosted fields added about 5 MB of footprint and 4 threads.
  - Limits: a hosted field ignores a rotating transform (scale applies to its frame, rotation
    does not). It is cut out, not covered, when a Rune popover or blur passes over it. Its
    accessibility element sits outside Rune's tree, appended after it, so the reading order is
    wrong.
- **macOS accessibility as shipped is substantial, and better than expected.**
  - What works: Rune's AccessKit fork exposes every Rune element to the NSAccessibility protocol
    with sensible roles, labels, values and stable ids. Rune-drawn text fields carry value,
    selection and the parameterised text attributes VoiceOver and Voice Control need: string,
    bounds, line and range for a position. Press, increment, set-value, set-selection, focus and
    scroll-to-visible all worked when called in-process.
  - The gaps:
    - The tree is built lazily: it is empty until an assistive client asks for it.
    - Hosted AppKit views are out of order in the tree.
    - Virtual-list rows have no count or position.
    - There is no context-menu action.
    - A Rune slider's value is not settable.
    - Password AutoFill, the Services menu and Writing Tools are not reachable from Rune's own
      fields; a hosted field gets them from AppKit.
- **The React layer runs unchanged on macOS** under Node 26 and Bun 1.4. Its accessibility tree is
  Rune's, with every `<view>` exposed as a group.

What I could not do here: any test that needs the window on screen. From about 03:20 every
window I opened landed on a Space that was not the active one, presumably because the owner was
in a full-screen app. Such a window draws no frames, and AppKit's external accessibility API
does not list it. So I could not measure the animation and scroll frame rates or the per-field
CPU, run the external VoiceOver-path dump, or repeat the hosted-field geometry checks. The
geometry checks did run earlier, while the window was visible; their results are below, but the
raw file was deleted, as explained under "Accessibility". Everything that needs a person, such as
typing, dictation and VoiceOver, is in the checklists below.

## Steps

| # | Step | State | Evidence |
|---|---|---|---|
| 1 | Build and run, Metal on the real GPU | Done | Build log figures below; `RUNE_GPU_LOG=1`: `GPU "Apple M5" (rune backend; Metal, IntegratedGpu)`, `a surface draws with Rune's Metal backend on Apple M5 (the default)`; `otool -L` lists Metal, QuartzCore and IOSurface and only system frameworks |
| 2 | Real-GPU numbers | Partly | Memory, extra instances, start-up and idle in `results/measure.jsonl`. Frame rate and CPU under animation, spring, scroll, blur and large window **not measured** (window off the active Space, so no frames) |
| 3 | Native text fields | Done in code; partly verified | `app/demo/src/native.rs`, `nativeui.rs`. Verified in an earlier run while visible: two-way text and selection, caret kept on state change, Return submits, secure field, multi-line field, Tab and Shift-Tab across, geometry under scroll, spring, fade, transform, popover and blur. The final runs (`results/selftest/selftest.json`) could only re-verify Tab order and multi-line, because hosted views are not placed in a window that is off screen. Per-field CPU and 1/20/200 fields not measured |
| 4 | Native controls (NSSwitch, NSSlider, NSButton, NSPopUpButton) | Done in code; partly verified | Bound both ways (`NControl`). Accessibility actions on them verified in the first run only; the final dumps show their placeholders |
| 5 | Accessibility | Mostly done | In-process dumps of every screen (`results/selftest/ax-*.txt`, `.json`), AppKit reference (`ax-appkit-reference.*`), React demo (`results/react/ax-*.txt`), actions (`selftest.json`), notifications (`notifications.jsonl`). The external AX dump ran but saw no window (off the active Space) |
| 6 | TypeScript on macOS | Done | Thread constraints below. `ts/app.ts` with `app/tshost` works unchanged under Node 26.15 and Bun 1.4.5 (`results/ts-*.json`). The full React layer also runs (`react/`) |
| 7 | For the owner to try | Done | `dev/run.sh`, `dev/README.md` |
| + | React demo on macOS (added during the work) | Done | `react/README.md`, `results/react/` |
| + | Bounce scrolling (added during the work) | Done, without the native-driver variant | "Bounce scrolling" below, `results/scroll/` |

## 1. Build and run

| | |
|---|---|
| Toolchain | Rust 1.99.1, pinned by `app/rust-toolchain.toml`; installed with the existing Homebrew rustup into `build/macos-rune/rustup` |
| Rune's `hello` example (Rune's workspace) | 2 min 38 s wall, 515 s CPU; 28.1 MB stripped |
| Our workspace from scratch (demo, minimal, tshost, axref) | 10 min 26 s wall, 2,108 s CPU, 4 jobs under `nice`, load average 9 to 11 |
| React addon (sharing the target folder) | 2 min 57 s |
| Binaries (stripped, release) | `rune-demo` 37.7 MB, `rune-min` 35.2 MB, `rune-tshost` 35.2 MB, React addon 34.4 MB |
| Links | Only system frameworks: AppKit, Metal, QuartzCore, IOSurface, CoreText, CoreGraphics, CoreVideo, AVFoundation, AVKit, CoreMedia, CoreAudio, AudioToolbox, ImageIO, Security, ServiceManagement, Network, UniformTypeIdentifiers, Carbon, ColorSync, libobjc, libiconv, libSystem |

Changes our Linux demo needed: **only the file watcher** in `app/livedb`. inotify became a
Linux-only dependency, and on macOS a kqueue thread watches the database and its `-wal` file
(`EVFILT_VNODE`, `NOTE_WRITE | NOTE_EXTEND`). Everything else compiled and ran unchanged.

How I know it draws with Metal on the GPU: `RUNE_GPU_LOG=1` prints the adapter and the backend
chosen for the surface: Rune's own Metal backend on the Apple M5, wgpu not used. There is no
CPU-first start on macOS when a Metal device exists. The footprint shows 23 MB of IOSurface
(drawables) and IOAccelerator regions (`results/footprint-*.txt`).

What the build fetched: crates from crates.io, Rune's source tarball from GitHub's codeload, and
one git dependency of Rune's workspace, `github.com/anomalyco/psychoscript`. npm packages came
from the npm registry for the React layer. Nothing else.

Telemetry and update checks: none in Rune's runtime. `rune-update` is not a dependency. Its OTLP
exporter is opt-in and loopback-only, and `dev/env.sh` unsets `RUNE_PERF` and
`OTEL_EXPORTER_OTLP_ENDPOINT`. npm runs with the update notifier, fund and audit off; Bun with
`DO_NOT_TRACK=1`.

## 2. Real-GPU numbers

This is Apple's GPU and macOS, not Linux, and not comparable hardware with the Linux figures
beside them. The load average was 4 to 18 during the runs, because other jobs share this Mac.

**Every figure here was taken while the window was on a Space that was not active.** macOS
reported it as not visible. Rune still drew the first frame and kept its drawables (the
footprint includes 23 MB of IOSurface), but nothing after that. Footprint is `footprint`'s
`phys_footprint`, the number Activity Monitor shows. RSS comes from `ps`.

| | macOS, M5, Metal (min / median) | Linux CPU painter, earlier proof (not comparable) |
|---|---|---|
| Minimal app, footprint | 49 / 52 MB (RSS 82 / 86 MB), 8 threads | PSS 64 MB default, 34 MB one arena |
| Task list, 1,000 rows, footprint | 67 / 71 MB (RSS 110 MB), 9 threads | PSS 84 MB default, 52 MB one arena |
| Task list with its 3 fields hosted as AppKit fields | 72 / 77 MB (RSS 114 MB), 13 threads | – |
| 2nd and 3rd instance | each instance the same as the first: minimal 45 to 49 MB, task list 67 MB. Nothing is shared between processes beyond system libraries | 38 to 43 MB each |
| CPU to first frame, minimal | 64 / 93 ms (wall 97 / 116 ms) | 10 ms |
| CPU to first frame, task list | 73 / 109 ms (wall 87 / 131 ms) | 25 ms |
| Idle | 0.0 % CPU; 0.3 wake-ups/s (minimal), 0.0 (task list) | 0 % / 2 to 4 |
| One-row change, animation, spring, 10,000-row scroll, blur; 1000x760 and 2400x1350 | **not measured**: no frames while off screen | see the Linux README |

Reading it:

- **Start-up CPU is higher than the Linux CPU painter**: about 64 to 110 ms against 10 to 25 ms.
  The likely reason is Metal device and pipeline creation; it was not traced.
- **Memory is in the same range as Linux with one malloc arena.** The GPU driver's share is
  inside these numbers.
- **The marginal cost of an instance is the full footprint.** On macOS a further instance costs
  as much as the first.
- `dev/measure.sh` holds the remaining modes, ready to run:
  - `rows`, `anim`, `anim-noblur`, `spring`, `scroll` and `fields`, each with
    `--size 2400x1350` for the large window;
  - Rune's own frame statistics, through `App::on_frame_encoded`: per-frame update and encode
    time, outcome and refresh rate, with process CPU from `getrusage`.

  They need the window on the visible Space for a few minutes.

## 3. Native text fields

### What was built

- **Text tab:** a single-line `NSTextField`, an `NSSecureTextField` and a multi-line
  `NSTextView`, each next to the same field drawn by Rune and bound to the same `TextEdit`.
  Typing in either updates the other.
- **Task list:** the new-task, title and notes fields switch to AppKit with the "AppKit fields"
  toggle or `DEMO_NATIVE_TASKS=1` (`dev/run.sh native`).
- **Many-fields tab:** `DEMO_FIELDS=N` hosted fields (`dev/run.sh many 200`).
- **Controls tab:** a probe field under a spring width, a fade, a scale-and-rotate, a popover, a
  blur pane and a scroll view.

### The component (excerpt)

`app/demo/src/native.rs` (578 lines with the controls) and `nativeui.rs`:

```rust
// One Rune element per field: Rune draws the box (fill, border, radius, focus ring); the AppKit
// field inside is borderless, transparent, themed from Rune's tokens, and placed by native_view.
pub fn native_text(s: &State, n: &NText, edit: &TextEdit, key: &str, t: Theme, lk: &Look, fill: Color, min_h: Option<f32>) -> El {
    n.sync(&edit.text, (edit.anchor, edit.focus), lk);          // state -> AppKit, only when different
    let focused = s.ns.focus == Some(n.id);
    let id = n.id;
    let inner = el().key(format!("{key}-host")).w_full()
        .chain_on_focus_change(move |s: &mut State, on: bool, _tx: &mut Tx| {
            if on { s.ns.focus = Some(id) } else if s.ns.focus == Some(id) { s.ns.focus = None }
        });
    let inner = match min_h { Some(h) => inner.h(h - 12.0), None => inner.h(n.line_height as f32) };
    row().key(key.to_string()).px(10.0).py(6.0).radius(8.0).fill(fill)
        .border(1.0, if focused { lk.accent } else { t.separator }).w_full()
        .child(inner.native_view(&n.slot))
}

// AppKit -> state: one Objective-C class (`Bridge`) is the delegate of every field and the target
// of every control. controlTextDidChange:, textDidChange:, the field editor's selection
// notification and control:textView:doCommandBySelector: (insertNewline: -> Submit,
// insertTab:/insertBacktab: -> next/previous key view) push events and wake Rune:
pub enum Ev { Text { id: u32, text: String, sel: (usize, usize) }, Sel { id: u32, sel: (usize, usize) },
              Submit { id: u32 }, Focus { id: u32, on: bool }, Value { id: u32, v: f64 } }
// poll() drains them into the TextEdits at the start of the next frame (bytes <-> UTF-16 converted).

// State -> AppKit, without moving the caret:
pub fn sync(&self, text: &str, sel: (usize, usize), look: &Look) {
    if self.native_text() != text {
        let old = self.native_sel_u16();
        /* setStringValue: / setString: */
        if let Some(old) = old && (sel == self.known_sel.get() || sel.1 > text.len()) {
            let n = text.encode_utf16().count(); let loc = old.location.min(n);
            self.set_native_sel_u16(NSRange::new(loc, old.length.min(n - loc)));   // caret stays
        }
    }
    if sel != self.known_sel.get() { /* the state moved the selection: apply it */ }
}
```

Theme: font (Inter when AppKit can find it, else the system font) and size, text and placeholder
colours from Rune's tokens, Aqua or DarkAqua appearance following Rune's dark mode, the
insertion-point colour, no bezel and no background. The Rune box draws the 8-point radius and
the border, and the border turns accent-coloured when focus is inside.

### Checks

| Check | Result | How established |
|---|---|---|
| Typing updates the state; selection maps both ways (UTF-16 to bytes) | Works | Verified in the running app (first self-test run, window visible): `insertText:` "Hello" gave state "Hello", sel (5,5); native selection {1,2} gave state (1,3) |
| State change updates the field without moving the caret | Works | Same run: the state became "Hello world" with the same selection; the native selection stayed {1,2} |
| Return submits | Works | Same run: `insertNewline:` gave a Submit and the handler ran |
| Tab and Shift-Tab between Rune and AppKit fields | Works, in a sensible order | Verified in the final run as well (Tab key events sent to our own window only): Rune single, AppKit single, Rune password, and so on. Out of the AppKit multi-line field, Tab moves on, with no tab character inserted. With Full Keyboard Access off, Rune's Tab visits only text fields and lists (`focus_machine.rs`, `tab_visits_all`) |
| AppKit's begin-editing callback on focus | Does not fire on focus, only on the first edit | First run. The focus state now comes from Rune's `chain_on_focus_change` on the host element |
| Position and clipping while scrolling | Clipped by the scroll view; hidden when scrolled out | First run, geometry probe: the clip view is `hidden = true` once the field is scrolled out |
| During a spring (layout animation) | Follows the spring frame by frame | First run: 188 to 388 pt width; already at 388 at the mid sample, which was taken late |
| Fading parent | The clip view's `alphaValue` follows (0.3) | First run |
| Transformed parent (scale 0.8, rotate 0.12 rad) | **Scale is applied to the frame, rotation is ignored** | First run: frame [70.8, 409.6, 310.4, 12.8]. The text inside is not scaled either: only its box is |
| Rune popover over the field | The field is **cut out** under the popover (a layer mask), so the popover appears to be on top | First run: `layer mask = true` on the clip view |
| Backdrop blur over the field | Same: cut out, not blurred | First run: mask set. A hosted view cannot be part of Rune's blur input |
| Resize | Not verified here | The field is placed every presented frame, so it should follow |
| Memory per field | About 1.7 MB and 1 to 2 threads each | Task list with 3 hosted fields against Rune's: +5 MB footprint, +4 threads (`results/measure.jsonl`). The threads are AppKit's text services |
| CPU per field, 1 / 20 / 200 fields | **Not measured** | Needs frames; `dev/measure.sh fields` is ready. From the code: each hosted view is re-placed on every presented frame, at a cost linear in the number of visible fields. 200 is a stress test, not a screen anyone would build |

### By hand: what to try, per field kind

Launch `dev/run.sh`, open the Text tab, and repeat each line in the Rune field (left) and the
AppKit field (right).

| Try | AppKit field (expected) | Rune field (expected, from the code) |
|---|---|---|
| Pinyin, Japanese (Kana), Korean (2-Set) input sources | Marked text with the candidate window at the caret. Committing updates the Rune state once | Works through winit's `NSTextInputClient` (marked text, `firstRectForCharacterRange`). Check where the candidate window sits |
| Press and hold a letter (é, ü) | The accent picker; the letter is replaced | Should work: it uses marked text through the same input client. **Verify** |
| Dictation (Fn Fn or the Dictation key) | Text inserted, with the dictation microphone at the caret | Rune's winit patch commits `insertText:` outside `keyDown:` for dictation and the emoji picker. Should insert. **Verify** that the microphone appears at the caret |
| Emoji and Symbols (Fn E or Ctrl Cmd Space) | Inserts | Should insert (the same patch) |
| Spell check and autocorrect | Red underline, autocorrect and the text-replacement bubble | Rune has `rune-spell` on `NSSpellChecker` (underlines, substitutions). No autocorrect bubble expected |
| Right-click: Look Up, Services, Writing Tools | All three in AppKit's text menu | Rune shows its own menu. It has Look Up (`platform/macos/lookup.rs`; also Ctrl Cmd D), but neither Services on a selection nor Writing Tools was found in the code. **Expect both missing** |
| Password AutoFill (password row) | Key icon and Passwords suggestions; `contentType` = password is set | **Not expected.** Rune's secure field has no AutoFill integration |
| Undo (Cmd Z) after typing | AppKit's undo, as one entry per typing run | Rune's own undo history (`rune-edit`) |
| Drag a selected word out and back in | Works, including into other apps | Rune has drag-out codecs (`rune-transfer`). Try dragging a word into another app's field |
| Voice Control: "click Rune single-line", "click Native single-line", then dictate | Both should be clickable by name, because both have labels. Dictation into the focused field | The Rune field's label comes through AccessKit. Voice Control's text editing commands ("select previous word") need the parameterised text attributes, which the Rune field has. **Verify** |

What a real `NSTextField` gets for free that Rune's own field lacks, from the code: password
AutoFill, the Services menu on a selection, Writing Tools, AppKit's text context menu
(Font, Substitutions, Speech, Transformations) and the system autocorrect UI. What Rune's field
already does natively on macOS: input methods, accent press-and-hold, the emoji picker,
dictation inserts, spell checking and Look Up.

## 4. Native controls beyond text

`NSSwitch`, `NSSlider` (0 to 100, continuous), `NSButton` (push) and `NSPopUpButton` (Small,
Medium, Large) sit on the Controls tab next to Rune-drawn equivalents, bound to the same state.
Each one's target-action goes through the same `Bridge` (`act:`) to an `Ev::Value`, and `sync`
writes a value back only when it differs.

Code size:
- 80 lines in `native.rs` for all four: one constructor `match` (5 to 12 lines per control) and
  one `sync` `match` (2 to 3 lines each);
- 10 to 15 lines of view code per control in `nativeui.rs`;
- plus the shared bridge, about 60 lines.

The controls take Rune's appearance through Aqua or DarkAqua, and the slider takes Rune's accent
through `trackFillColor`. The switch and the pop-up follow the system accent colour; they cannot
be tinted.

A general component in our layer, native on the Mac and drawn by Rune on our OS:

```rust
// Rust: one call site, two implementations behind a cfg or a runtime choice.
pub trait Platform { fn native_controls(&self) -> bool; }
pub fn switch<S>(key: &str, label: &str, on: bool, set: fn(&mut S, bool)) -> El;
pub fn slider<S>(key: &str, label: &str, v: f64, range: RangeInclusive<f64>, set: fn(&mut S, f64)) -> El;
pub fn text_field<S>(key: &str, label: &str, edit: &TextEdit, edit_mut: fn(&mut S) -> &mut TextEdit) -> TextField<S>;
//   .secure() .multi_line() .placeholder() .on_submit(..) .content_type(ContentType::Password)
// On macOS: a NativeSlot<NSView> created once per key (kept in a per-window registry keyed by
// the element's stable key), sync() in the view, events through one bridge into poll().
// Elsewhere: Rune's own element with the same key, label and role.
```

```tsx
// TypeScript / React: the same intrinsic, the host decides.
<Switch testID="wifi" label="Wi-Fi" checked={on} onChange={setOn} />
<TextField testID="title" label="Title" value={title} onChangeText={setTitle} onSubmit={save} secure={false} />
// rune-react's host keeps the NativeSlot per node id. Value and selection travel in the same
// patch ops as Rune's own inputs (set input value). Native events come back as the same
// input and change events, so components do not know which one they got.
```

Limits:
- **Blur:** a hosted view is not part of Rune's backdrop; Rune cuts it out instead.
- **Transforms:** scale moves the frame; rotation and skew are ignored.
- **Z-order:** Rune masks the hosted view where its own surfaces pass over it. True interleaving
  is not possible; a Rune shadow cannot fall on a native control.
- **Animation:** position and size follow on every presented frame. Opacity works. A transform
  animation does not.
- **Theming:** limited to what AppKit exposes: appearance, font, colours, `trackFillColor`. The
  switch's and the pop-up's shapes and accent are the system's.
- **Cost per control:** one NSView hierarchy (container, clip view, control) and about 1 to 2 MB
  for a text field.
- **Accessibility:** see below. The control is exposed by AppKit, outside Rune's tree, appended
  after Rune's elements.
- **Off screen:** hosted views are placed only by presented frames
  (`window/host/draw/reacquire.rs`, `update_draws`). In a window that draws nothing (covered, or
  on another Space) they stay hidden at zero size, and so does their accessibility element.

## 5. Accessibility: what macOS sees

### How Rune exposes it

- Rune vendors a patched `accesskit_macos` (`vendor/accesskit_macos`, its patch file in the same
  folder). Its additions:
  - headings, scroll areas, custom actions;
  - forwarding of native `NSView` subviews;
  - long text, table cells.
- The window's `WinitView` is subclassed at run time by AccessKit's `SubclassingAdapter`. Every
  Rune element becomes an `AccessKitNode`, an `NSAccessibilityElement` subclass that implements
  the method-based NSAccessibility protocol.
- **On by default, but lazy:**
  - The adapter is created after the first frame.
  - The tree is built when an assistive client first asks for it, and the adapter goes idle
    after 30 s without requests.
  - The app becomes active when a client sets `AXManualAccessibility` or
    `AXEnhancedUserInterface` (`a11y/macos/app.rs`).

  Measured: with no client, the window's accessibility children were the title-bar buttons
  only (6 elements). After `AXManualAccessibility` was set, there were 26 on the Basics screen.
  VoiceOver and Voice Control trigger this on their own; whether they do so in time must be
  checked by hand.
- Stable ids: the `key` of an element becomes `accessibilityIdentifier`, so `tab-basics`,
  `rune-switch` and the React demo's `testID`s are all there.

How the dumps were made:
- **In-process walker** (`app/axdump`):
  - It calls the attribute API, then the method-based protocol, which AccessKit's nodes answer
    only through `isAccessibilitySelectorAllowed:`.
  - It records role, subrole, title, label, value, enabled, focused, frame, actions, settable
    attributes and parameterised attributes, and samples the text attributes.
  - It walks windows only. The menu bar was dropped after the first dump showed the user's
    recent items there; those dumps were deleted.
- **Rust demo:** the dumps run inside the self-test (`dev/run.sh a11y`). Rune's offscreen
  `snap` forces frames when the window is not visible.
- **React demo (Node):** an Objective-C dylib loaded with `DYLD_INSERT_LIBRARIES`
  (`dev/axnotify/axdumpinject.m`, `react/a11y.sh`). Node and Bun are ad hoc signed without the
  hardened runtime, so this works. Note that macOS's protected `/usr/bin/env` and
  `/usr/bin/timeout` drop `DYLD_*` variables; the scripts avoid both.
- **Notifications:** logged by interposing `NSAccessibilityPostNotification` (`dev/axnotify/`).

The terminal is trusted for Accessibility (`AXIsProcessTrusted() = true`, read without
prompting). The external walker (`dev/swift/axdump-external.swift`, `dev/run.sh a11y-external`)
ran, but found **no windows**: the app's `AXWindows` and its children were empty, because the
window was on an inactive Space. To be run again while the window is visible.

### What is exposed (in-process dumps)

| Element | Rune-drawn (as shipped) | AppKit, hosted in Rune | Plain AppKit window (reference) |
|---|---|---|---|
| Tab | `AXRadioButton`/`AXTabButton`, title, value 0/1, Press, id | – | – |
| Button | `AXButton`, title, Press, id | `AXButton`, title, Press | `AXButton`, title, Press (id on the control, not the cell) |
| Switch | `AXCheckBox`/`AXSwitch`, value 0/1, Press, id | as plain AppKit | `AXButton`/`AXSwitch`, value, Press, id |
| Slider | `AXSlider`, value, Increment/Decrement, id; **value not settable** | as plain AppKit | `AXSlider`, value **settable**, Increment/Decrement, a value-indicator child |
| Pop-up | Our Rune stand-in is an `AXButton` ("Size: Medium ▾"): Rune has no pop-up role | `AXPopUpButton`, value, ShowMenu, Press | `AXPopUpButton`, value, ShowMenu, Press |
| Single-line field | `AXTextField`, title, value, settable Value/Focused/SelectedTextRange, 8 parameterised attributes (string, attributed string, bounds, line for index, range for line/position/index, style range), Press. No ShowMenu, no Confirm | as plain AppKit | `AXTextField`, value, ShowMenu, Confirm, settable also SelectedText and VisibleCharacterRange, 9 parameterised attributes (adds RTF) |
| Multi-line field | `AXTextArea`, the same set, insertion-point line number | as plain AppKit | `AXTextArea` in an `AXScrollArea`, 10 parameterised attributes |
| Password field | `AXTextField`/`AXSecureTextField`, no value exposed, settable Value | as plain AppKit | the same |
| Heading | `AXHeading`, level as value | – | – |
| Status line | `AXGroup`/`AXApplicationStatus` with title | – | – |
| Scroll view | `AXScrollArea`, ScrollUp/DownByPage | – | `AXScrollArea` with scroll bars |
| 10,000-row list | `AXList` with only the mounted rows (72, then 120 after scroll-to-visible), each an `AXGroup` with an id and **no label**, and its texts as children. **No row count, no position in set** | – | (`NSTableView` would expose rows and count) |
| Hosted view's placeholder | An empty `AXGroup` with the key as id, in place | – | – |
| React `<view>` | `AXGroup`/`AXApplicationGroup` with a generated id (`n48`) for every wrapper: noisy for VoiceOver's group navigation | – | – |

Where the hosted views sit in the tree:
- When placed, AppKit's elements are appended **after** all of Rune's elements in the window's
  children (`vendor/accesskit_macos`, `subclass.rs`, the native-subview forwarding).
- Rune's element for the field stays an empty group at the right place (`a11y/node.rs`).
- So VoiceOver reads the hosted field at the end of the window, not between its label and the
  next control, and the empty group in its place is read as "group".
- This was seen in the first run, while the window was visible. In the final dumps the hosted
  views are absent, because they were not placed off screen.

Actions called in-process (`results/selftest/selftest.json`):

| Action | Rune-drawn | AppKit (hosted, first run; reference window) |
|---|---|---|
| Press on switch | Toggled the state | Reference: toggled (`axref-actions.txt`) |
| Increment on slider | 40 → 45 in the state | Not re-verified (not placed) |
| Press on button | Handler ran (presses 1) | Not re-verified |
| Set value on text field | State became "Set through AX on Rune" | Not re-verified |
| Set selected text range | State selection became (2,5) | – |
| Set focused | Rune focus moved to the field | Not re-verified |
| Scroll to visible on the last mounted row | Mounted rows went from 72 to 120 (the list scrolled) | – |

Notifications posted (703 in one self-test):
- `AXUIElementDestroyed` 636, as rows and screens unmount;
- `AXValueChanged` 53;
- `AXTitleChanged` 4;
- `AXSelectedTextChanged` 4;
- `AXAnnouncementRequested` 6, on the window.

**No `AXFocusedUIElementChanged` was seen**, although Rune focus moved many times. This is likely
because the app was never active: AccessKit reports focus only for a focused window. To check
with VoiceOver.

### By hand: what to check (no system setting is changed by our scripts)

Launch `dev/run.sh` (and `dev/run.sh react` for the React layer). Do each step on the Rune-drawn
field or control, then on the AppKit one beside it.

| Setting | Do | Expect, and why |
|---|---|---|
| VoiceOver (Cmd F5) | VO-Right through the Basics tab, then the Text tab | Tabs read as "Basics, selected, tab, 1 of 8" (the radio-button and tab-button roles). On the Text tab, the hosted AppKit fields are read **at the end of the window**, after everything Rune draws, with an empty "group" in their place: the ordering gap above. In the 10,000-row list, rows are read by their texts, with no "row 5 of 10,000" |
| VoiceOver text | In the Rune single-line field: VO-Shift-Down, then arrows and Ctrl-Option-Shift-arrows | Character, word and line echo should work (the parameterised text attributes are present). Compare with the AppKit field |
| Voice Control | "Show names", "Show numbers", "click Rune switch", then "type hello" in each field | All Rune controls should get names and numbers. Dictation into the Rune field goes through the same input path as typing |
| Full Keyboard Access (System Settings, Keyboard) | Tab around | Off: Rune's Tab visits text fields and lists only, like AppKit. On: Rune reads the keyboard navigation preference (`platform/preferences.rs`) and visits every control. Hosted AppKit controls follow AppKit's own rule |
| Increase Contrast | Turn it on | Rune exposes the setting to the app but restyles nothing by itself; the demo does not use it, so nothing should change. AppKit controls become more contrasted |
| Reduce Motion | Turn it on, open Visual | Springs jump to their end and loops hold still (`Cx::system_reduced_motion`, applied by Rune's motion code) |
| Reduce Transparency | Turn it on, open Visual | The blur pane draws its fill only, without blur |
| Larger text | macOS has no Dynamic Type. Try Accessibility > Display > Text Size, if this macOS version has it (per-app text size), and the display's "larger text" scaled resolution | A scaled resolution scales everything, like any app. For the per-app text size, Rune reads a text scale (`Cx::system_text_scale`, `platform/macos/text_scale.rs`) and leaves it to the app to apply; our demo does not apply it |
| Dark mode and accent colour | Switch in System Settings | Rune follows dark mode (`Cx::system_dark`) and the accent (`controlAccentColor`); the hosted fields follow through their appearance |

Current settings, read with `defaults read` (nothing changed):
- Dark mode is on.
- The accent colour is the default (multicolour).
- Full Keyboard Access is off (`AppleKeyboardUIMode` unset).
- The scroll-bar setting is the default (automatic).
- The reduce motion, reduce transparency and increase contrast keys could not be read from
  `com.apple.universalaccess` without extra permission, so their state is unknown.

Rune samples all of these in `input/host_events.rs`.

### Conclusion on accessibility

- **As shipped,** Rune gives macOS a real, fairly complete accessibility tree. It has the right
  roles for buttons, tabs, switches, sliders, headings, lists, scroll areas, text fields and
  password fields. It has labels, values, stable identifiers, the text attributes VoiceOver and
  Voice Control use, working actions, and value and text-change notifications. That is more
  than most self-drawn toolkits give.
- **Hosting AppKit fields adds** the system text services Rune's own field does not reach:
  AutoFill, Services, Writing Tools and AppKit's text menu. Each also comes with AppKit's own
  complete accessibility element. It costs the ordering problem above.
- **Missing, and what closing each gap would take:**

  | Gap | Where | Fix | Whose code | Effort |
  |---|---|---|---|---|
  | Hosted views appended at the end of the tree | `subclass.rs` in Rune's AccessKit fork | Splice each native view where its placeholder node is | Rune | Small; possible ourselves only as a fork |
  | Virtual list without count and position | AccessKit fork | Map `size_of_set` and `position_in_set` (Rune already does this for Windows) | Rune | Small |
  | No ShowMenu action | AccessKit fork | Map `ShowContextMenu` | Rune | Small |
  | Slider value not settable | Rune's slider role or the fork | Accept `SetValue` | Rune | Small |
  | No pop-up role | Rune | A pop-up role | Rune | Small |
  | Lazy tree | Rune | Nothing to fix if VoiceOver activates it in time; check by hand | – | – |
  | Focus-change notification | Rune | Re-check with an active window | – | – |
  | Noisy groups in React | Our React host | Mark layout-only views as ignored or presentational | **Ours** | Small |
  | AutoFill, Services menu, Writing Tools on Rune's own field | – | Host the AppKit field instead (what this spike does) | Ours | – |

  Rune takes no pull requests. The Rune items are therefore requests to its owner, or patches
  we carry.

## 6. TypeScript on macOS

From Rune's code:
- The window and event loop must run on the process's main thread. winit panics otherwise
  (`vendor/winit/src/platform_impl/macos/event_loop.rs`).
- Rune's `run` never returns while a window is open. It uses neither `pump_events` nor
  `run_on_demand`.

What this means for the two hosting options:

- **(a) Node-API addon in a Node or Bun process:** the addon must call `run` on the JavaScript
  main thread, and the app's JavaScript runs in a worker. This is exactly what the React layer
  does (`dev/launch.mjs`). It works on macOS unchanged on Node 26.15 and Bun 1.4.5
  (`react/README.md`).
  - Cost: a second JavaScript isolate.
  - Alternative: Rune's `rune::embed::LayerHost`, which renders into a host-owned
    `CAMetalLayer` while the host owns the run loop. It is the only path that would let a Node
    event loop stay on the main thread, but Node has no AppKit run loop to give it.
- **(b) A separate host process driven over a pipe** (`rune-embed`'s NDJSON stdio, or our
  `tshost`): no constraint on the JavaScript side at all. The host's main thread is Rune's.
  - `ts/app.ts` with `app/tshost` ran unchanged:

    | Runtime | Tree on screen | Click round trip | Script footprint | Host footprint | Frames while the script was busy for 1.6 s |
    |---|---|---|---|---|---|
    | Node 26.15 | 1,033 ms | 36 ms | 35 MB | 97 MB | 17 |
    | Bun 1.4.5 | 781 ms | 30 ms | 8 MB | 97 MB | 48 |

  - The frames-while-busy counts were taken with the window possibly covered; they show only
    that the host keeps drawing.

## Bounce scrolling (rubber-band) on macOS

The owner asked whether Rune can match macOS's bounce scrolling in lists, and whether a native
scroller could be used on the Mac.

### What Rune does today (read from the code at our revision)

| Situation | Behaviour | Where |
|---|---|---|
| macOS as shipped, trackpad | AppKit's momentum drives the coasting, but the offset is **clamped at both ends**: no stretch and no bounce; the list stops dead. winit folds AppKit's momentum phase into ordinary phases, and Rune infers momentum from a gesture that begins within 50 ms of the previous one ending | `runtime/scroll/trackpad.rs` (`NATIVE_DEFAULT` is on only for Linux and the BSDs); `runtime/scroll/x/lock.rs` (`MOMENTUM_GAP = 0.05`); `runtime/input/pointer/wheel.rs` (`clamp(0, max)`); `vendor/winit/.../macos/view.rs` (phase mapping) |
| macOS, wheel mouse | Each notch eases to a clamped target; no bounce | `pointer/wheel.rs` (`wheel_notch`); `input/host_events/wheel.rs` |
| `App::trackpad_momentum(true)` on macOS | **No double momentum.** AppKit's momentum-began event "catches" Rune's own coast at once. The momentum deltas are then applied like a continuing finger drag, with rubber-band resistance at the edge. When the momentum ends, Rune springs back | `trackpad.rs` (`trackpad_catch`, `trackpad_ended`); `runtime/scroll/touch.rs` |
| `OverscrollBehavior` | `Auto` (default: chain to the outer view at the end, rubber-band if the window allows), `Contain` (no chaining) and `None` (no chaining, no rubber-band); per element, per axis | `el/scroll/overscroll.rs` |
| Scroll bars | Rune reads `AppleShowScrollBars` and `NSScroller.preferredScrollerStyle` (overlay or legacy) and watches for changes. The bar itself is drawn by rune-kit (thumb drag, track paging, jump-to-click) | `platform/scroll_bars/mac.rs`; `rune-kit-core/src/scroll_bar.rs` |

Constants:
- **Rubber band:** `RUBBER_COEFF = 0.55` and `RUBBER_DIM = 300` pt, applied as
  `over * 0.55 / (1 + |over| * 0.55 / 300)` (`touch.rs`). This is the formula publicly
  reverse-engineered from iOS's `UIScrollView`, `(1 - 1/(x·c/d + 1))·d` with c = 0.55, but with
  a fixed d = 300 pt where iOS uses the view's size.
- **Spring back:** a critically damped spring with ω = 14 /s. It snaps once the error is under
  0.1 pt and the speed under 1 pt/s.
- **Momentum decay** (Rune's own coast, not used on macOS unless switched on): 2.002 /s, iOS's
  0.998 per millisecond.
- **Velocity:**
  - a 60 ms least-squares window;
  - a fling is dropped if the fingers rest for 100 ms;
  - minimum 40 pt/s, maximum 8,000 pt/s;
  - an edge hit during a coast hands the coast's velocity straight to the spring.

Measured with a synthetic trace. The trace was fed through Rune's own inspect socket, which calls
the runtime's wheel handler and does not go through the system. Rune's virtual clock ran at
120 Hz. The gesture: at the top of the 1,000-row list, a 120-pt finger pull, then AppKit-style
momentum events (11 pt per frame, decaying by 0.95 per frame for 0.6 s). See
`results/scroll/trace-*.json` and `trace.svg`.

- **As shipped:** the offset stays at 0 throughout. The ends are hard.
- **`trackpad_momentum(true)`:**
  - the finger pull shows as 62 pt of stretch;
  - the momentum keeps stretching it, to 122 pt at 0.73 s, for as long as AppKit sends
    momentum;
  - it then springs back to within 1 pt in 0.49 s.

![trace](results/scroll/trace.svg)

How far this is from AppKit, from public descriptions and ordinary use rather than a measured
`NSScrollView` curve:
- `NSScrollView` handles a fling into the end with a short bounce. The content overshoots by an
  amount that depends on the speed, then returns, **while the remaining momentum events are
  ignored**.
- Rune instead keeps stretching for the whole momentum phase, here 0.6 s, and only then springs
  back. A flick into the end will feel sticky and long in Rune.
- The slow pull-and-hold should feel close: same resistance law, same kind of return.
- I tried to feed the same trace to an `NSScrollView` in-process, with scroll `NSEvent`s built
  from `CGEvent`s and passed to `scrollWheel:` (`axref --scroll-trace`). The scroll view ignored
  them, even mid-list, so I have no measured AppKit curve to compare.

Rune could rubber-band while keeping AppKit's momentum, but no such mode exists. It would need,
inside Rune:
- momentum marked reliably: a winit patch, or keeping the inferred momentum flag on;
- a phased-delta branch in `wheel_scroll_for` (`runtime/scroll/x.rs`) that applies `rubber_band`
  to the accumulated travel instead of the clamp;
- at the end of momentum, a spring back seeded with the momentum's velocity.

That is a few dozen lines, all in Rune's own code: not something we can do from the app.

### The comparison modes for the owner

- `dev/run.sh scroll-rune`: a 1,000-row virtual list, and a 50-row list nested inside a 40-row
  list, Rune as shipped.
- `dev/run.sh scroll-bounce`: the same with `App::trackpad_momentum(true)`, the best
  configuration available without changing Rune.
- `dev/run.sh scroll-appkit`: the same content in a plain AppKit `NSScrollView`: 1,000 stacked
  label rows, plus a nested scroll view. This is the reference feel.
- `scroll-native` (a real `NSScrollView` driving Rune's offset) was **not built**. The reasons:
  - I could not have tested it: the window was off screen.
  - From the code, much of it would fight Rune; see below.

### A native NSScrollView as the scroll driver: what would and would not work (not built)

- **Offset:** read the clip view's bounds every frame and push it into Rune with
  `Tx::scroll_to_instant`. Rune clamps that offset and stops any coast
  (`runtime/scroll/offset.rs`, `interrupt_scroll_coast`). The overscroll part must therefore be
  drawn by the app as a translate on the content. That is possible in our code, with one frame
  of lag behind AppKit's own animation.
- **Hit testing:**
  - An `NSScrollView` above the Metal view takes clicks, hover and selection from Rune's
    content.
  - It needs a subclass whose `hitTest:` returns itself only for scroll-wheel events, and only
    the scroller area otherwise. That is fragile but known.
  - Below the Metal view, it never receives the wheel.
- **Nested scroll views:** each Rune scroll view needs its own `NSScrollView`. Chaining becomes
  AppKit's, and Rune's `OverscrollBehavior` no longer applies.
- **Virtual list:** works, since Rune decides the rows from the offset.
- **Scroll-linked bindings and sticky headers:** work from Rune's offset, but with the one-frame
  lag. The overscroll translate must be applied to them too.
- **Keyboard and accessibility scrolling:** these move Rune's offset, which must then be written
  back to the clip view. There are two sources of truth.
- **Inside Rune:**
  - an API to set an offset per frame that may overscroll and does not cancel motion;
  - or a host hook to feed external scroll positions.

  Without these, it is all host code working around Rune.

The other framework being weighed (Native Shell) also does its own offsets and bounce over
AppKit. The rubber-band mode described above, added inside Rune, is the cleaner route.

### By hand: what to try, in each of the three modes

| Gesture | AppKit (reference) | Rune as shipped | Rune bounce |
|---|---|---|---|
| Two-finger scroll in the middle | Smooth, 1:1 | 1:1 (the same deltas) | 1:1 |
| Flick into the end | Short bounce, then rest | Stops dead at the end | Stretches for as long as momentum lasts (up to 300 pt), then springs back: longer than AppKit |
| Slow drag past the end, and hold | Resists, holds, springs back on release | Will not move past the end | Resists (same law), holds, springs back |
| Flick, then touch to catch | Stops at once | Stops | Should stop (Rune's catch) |
| Wheel mouse | Steps, no bounce | Eased steps, no bounce | The same |
| Scroll bar drag | AppKit's scroller | Rune's thumb (overlay style when the system's is) | The same |
| Nested list: scroll the inner list to its end and keep going | The outer list takes over on the next gesture | Chains to the outer list (`Auto`) on the next run, not mid-gesture | The same, and the inner list rubber-bands first |

## Bugs and gaps in Rune hit on macOS

| What | Where |
|---|---|
| Hosted views are placed only by presented frames. In a covered or off-Space window they stay hidden at zero size, so they cannot be focused and are absent from accessibility | `window/host/draw/reacquire.rs` (`update_draws` on the draw path) |
| Hosted view under a rotating transform: rotation ignored, scale applied to the frame only | `native_view/draw.rs` (draw entries carry a rect, not a transform) |
| Hosted views' accessibility elements appended after Rune's nodes instead of in place | `vendor/accesskit_macos` (`subclass.rs`, native subview forwarding) |
| `size_of_set` and `position_in_set` not mapped on macOS (they are on Windows) | `vendor/accesskit_macos` |
| `ShowContextMenu` not mapped to `AXShowMenu` | `vendor/accesskit_macos` |
| No rubber-band while AppKit drives momentum; with `trackpad_momentum(true)` the stretch lasts for the whole momentum phase | `runtime/scroll/x.rs` (`wheel_scroll_for`), `trackpad.rs` |
| A covered window draws no frames. React updates that arrive after an inspect action wait for the next frame, so the inspect `wait` times out. Rune's own `snap` renders offscreen and unblocks it | `tooling/inspect_socket`; `window/host/inspect.rs` (offscreen fallback used by `action` and `snap`, not by `wait`) |
| `El::text_input` is exposed as `AXTextArea` unless `.single_line()` is set. That is easy to miss when porting: our Linux demo had it wrong, now fixed | `a11y/roles.rs` |

None of these needed a change to Rune to get the spike done. **Nothing in Rune was patched.**

## Left on disk outside this worktree

Everything is under the main checkout's gitignored `build/macos-rune/`: 9.3 GB in all, of which
`owner-demo/` (36 MB) belongs to the coordinator. One exception, now removed: npm's optional
`fsevents` install ran node-gyp, which downloaded Node's headers into
`~/Library/Caches/node-gyp` (64 MB). I deleted that folder, and `dev/env.sh` now prevents it.
The pre-existing `~/.cargo` and `~/.rustup` were not modified.

To remove everything, delete `build/macos-rune/`, but keep `owner-demo/` while the owner's copy
is in use.

| Path (under `build/macos-rune/`) | Size | What |
|---|---|---|
| `target/` | 7.6 GB | Build output: demo, minimal app, tshost, axref, React addon |
| `rustup/` | 562 MB | Toolchain 1.99.1. The stray stable 1.100.1 has been uninstalled |
| `cargo/` | 270 MB | crates.io registry and git checkouts |
| `rune/` | 252 MB | Rune at the pinned revision (from the tarball) |
| `npm-cache/`, `swift-cache/`, `tmp/` | 170, 139, 3 MB | Caches and temporary files |
| `react-src/` | 121 MB | `desktop/react-rune-spike` at `f3b0694`, with `node_modules` and the addon |
| `dl/`, `baseline/`, `kitspike/` | 108, 103, 3 MB | Downloads, the first (1.100.1) binaries, the old spike exported for reading |
| `run/` | 6.5 MB | Databases, sockets and logs of the runs |
| `bin/` | 264 KB | Our small tools: `ax-trusted`, `axdump-external`, `libaxnotify.dylib`, `libaxdumpinject.dylib` |
| `*.log` | 200 KB | Build logs |
