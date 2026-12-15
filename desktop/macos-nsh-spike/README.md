# Native Shell on macOS: build, accessibility, text fields, scrolling, numbers

A proof on an Apple Silicon Mac (M5, current macOS) of Native Shell (NSH, `longbridge/nsh`,
Apache-2.0) 0.9.0, the version the Linux spike used (`spike/kit-nsh`). It runs our existing NSH
demo, the same TSX app as on Linux, plus three screens added here (controls, scroll, fields). It
measures what macOS accessibility sees with the same method and tools as the Rune proof
(`spike/macos-rune`, `desktop/macos-rune-spike/`, spec 02 section 10.23), so the two can be
compared like for like.

Everything ran inside the project folder (`build/macos-nsh/`, gitignored). Nothing was installed
on the Mac. No system setting or permission was changed, and no input was sent through the
system. Windows were opened inactive, one at a time, and closed.

## Verdict

- **NSH builds and runs on macOS with no Xcode, and our demo needed one change.**
  - `nsh package --target macos` uses only the command line tools already on the machine.
  - The one change was the SQLite module's file watcher: Linux's inotify became kqueue (about 70
    lines, `app/ext/kit-sqlite/src/lib.rs`).
  - Every screen came up: basics, the SQLite task list, the 10,000-row list, text, visuals,
    motion, and the screens added here (controls, scroll, fields).
  - Packaged app: 18 to 19 MB, stripped. Cold build: about 3 minutes. A rebuild relinks the
    runner in about 70 s.
- **Accessibility: NSH meets D56's "some degree of accessibility on the Mac", and it is a
  better start than Rune's.** Every element is a real `NSView` that answers the method-based
  `NSAccessibility` protocol. Through that protocol, these are all present:
  - Roles: buttons, tabs, checkboxes, switches, sliders, headings, scroll areas, static text,
    and AppKit's own text fields.
  - Labels from `accessibilityLabel`, and values and states from `accessibilityState`.
  - `testID` as the accessibility identifier.
  - Press, increment and decrement, which work when called.
  - The order of the tree is the visual order, and layout-only wrappers are not elements, so
    there is no "group" noise.
  - The text fields are real AppKit fields **in their place** in the tree. This is the gap Rune
    has: its hosted fields are appended at the end of the window.
- **The gaps are NSH's to close, and they are the kind its contributing rules invite without an
  issue first.** They come under "bug fixes" and "refinements of existing behavior: better
  input, focus and accessibility". The list:
  - No way to scroll from accessibility: no scroll-by-page, no scroll-to-visible, and a
    read-only scroll bar. In a long or virtualised list, VoiceOver cannot reach rows that are
    not mounted.
  - The select is an `AXComboBox` without `ShowMenu`, not an `AXPopUpButton`.
  - The slider's value is not settable.
  - A `testID` on a base Input, Slider or Select stays on a wrapper and never reaches the
    element.
  - No live-region announcement was seen for our `accessibilityLiveRegion="polite"` status
    line.
  - The virtualised list gives no row count.
- **One question is still open and needs a person.** The in-process dump through the old
  attribute API sees every NSH view as `AXUnknown` and ignored. Through the method protocol, it
  sees the real roles.
  - A control test (`dev/swift/legacyprobe.swift`) settles where this comes from. Any `NSView`
    configured with the modern setters (`setAccessibilityRole:` and so on) answers the old API
    this way inside its own process. It is AppKit, not NSH.
  - So the method view is very likely what VoiceOver gets.
  - But a dump from outside, through the accessibility server, could not see the window on
    this machine, which is the same limit the Rune job hit. Only VoiceOver by hand will confirm
    it. See "What could not be checked".
- **Memory and start-up are lower than Rune's on memory and somewhat higher on CPU.**
  - Footprint: minimal app 20 MB (Rune 49 to 52), task list with 1,000 rows 33 MB (Rune 67 to
    71). Both apps' windows were off the active Space. NSH's window surfaces were purgeable at
    the time of the reading; Rune's 23 MB of IOSurface was not. Without IOSurface, the figures
    are NSH about 20 and 27 MB against Rune's 26 to 29 and 44 to 48 MB.
  - An AppKit text field costs about 30 KB in NSH, against about 1.7 MB per hosted field in
    Rune.
  - CPU to the first frame with content: about 117 ms (minimal) and 135 ms (task list), against
    Rune's 64 to 109 ms. The measuring points differ; see "Numbers".
  - Idle: 0 % CPU and 0 wake-ups per second.
- **Scrolling: NSH copies `NSScrollView`'s curves and documents its own measurements of it.**
  - Dragging past an edge shows a twentieth of the drag.
  - A flick into an end bounces out and back in about 0.6 s. The momentum events that come after
    are ignored, as AppKit does.
  - Rune's bounce mode, by contrast, keeps stretching for the whole momentum phase.
  - I could not record NSH's curve on this machine, because its scrolling runs on the display's
    frames and the window was never on screen. The curve here is computed from NSH's constants.
    It agrees with the `NSScrollView` figures that NSH's source reports.

## Steps

| # | Step | Result | Evidence |
|---|---|---|---|
| 1 | Build and run NSH 0.9.0 and the demo | Done. CLT only, no Xcode. One change to our Rust module (kqueue). All screens up | `dev/build.sh`, `app/`, "1. Build and run" |
| 2 | Accessibility, the Rune job's method | Done in-process, all 8 screens, two walks (attribute API, and the methods). Actions called. Notifications logged. Outside dump: no window visible (same limit as Rune) | `results/selftest/`, `results/ax-external/`, `results/ax-server/`, "2. Accessibility" |
| 3 | Text fields | Real `NshTextField` (`NSTextField`), `NshSecureTextField`, and `NshTextView` (`NSTextView`) in an `NSScrollView`, in place in the tree. Services read from the code. Cost per field measured | `results/selftest/views-*.txt`, `results/measure.jsonl`, "3. Text fields" |
| 4 | Scrolling | Read from the code, with constants. In-process trace built, but no movement (window never on screen). Curve computed from the constants instead. A 1,000-row mode for the owner | `results/scroll/`, `dev/axinject/src/scrolltrace.rs`, `dev/scroll_curves.py`, "4. Scrolling" |
| 5 | Numbers | Footprint, instances, first frame, idle and fields, 3 runs each. No frame rates (window not visible) | `results/measure.jsonl`, `results/footprint-*.txt`, "5. Numbers" |
| 6 | For the owner | `dev/run.sh`, one line per mode, plus a by-hand checklist | "6. By hand" |

## 1. Build and run

- **Inputs.** Two downloads, both checked against their published SHA-256:
  - the NSH 0.9.0 CLI for macOS arm64, from GitHub releases. It contains the `nsh` binary
    (reports `nsh 0.9.0 (24aaed6)`) and a prebuilt `runtime/macos`;
  - NSH's 0.9.0 source tarball, for reading only.

  The build itself fetched 498 crates from crates.io (431 MB of registry). Rust is the
  toolchain the Rune job already had (1.99.1), used read-only.
- **What the build needs.** `nsh package --target macos -o <dir> .` compiles a fat-LTO "runner"
  from crates.io sources, with our `kit-sqlite` module linked in, and packages an ad hoc signed
  `.app`.
  - It needs `cc`, `ld`, `codesign` and `swiftc`, all from the command line tools. No Xcode.
  - The hardened runtime is off when signing ad hoc, which is what lets
    `DYLD_INSERT_LIBRARIES` work for our in-process checks.
- **Times** (4 jobs, under `nice`, load average 3 to 5):
  - cold build: 187 s, of which 160 s is the runner;
  - each rebuild after a TSX or `nsh.json` change relinks the runner: 68 to 70 s;
  - the TSX bundle itself takes milliseconds (23.9 KB of JS, 31.1 KB of QuickJS bytecode).
  - `nsh dev` (hot reload) was not tried.
- **Size.** The demo's executable is 18.7 MB stripped; the bundle is 18 MB. The minimal app is
  18.2 MB stripped (22.8 MB as built). Rune's demo is 37.7 MB.
- **Linked.** System frameworks only: AppKit, Foundation, CoreFoundation, CoreGraphics,
  CoreText, QuartzCore, ImageIO, IOSurface, IOKit, Network, Carbon, CoreServices, libobjc,
  libsqlite3, libiconv and libSystem. The runtime's SQLite is the system's.
- **Changes the demo needed for macOS:**
  - `kit-sqlite`: inotify became a kqueue watch on the directory, the database and its `-wal`
    file. The `-wal` watch is re-added after NOTE_DELETE. An empty parent directory now means
    ".". inotify is now only a Linux dependency;
  - `App.tsx`: the window size moved to `defaultSize` with `restoreBounds={false}`. The old
    `width` and `height` props were ignored on macOS, and the window opened at 1200x800;
  - `nsh.json`: `dataDir` and `logDir` under `${homeDir}`, so that runs with `HOME` inside
    `build/` keep data there; more environment variables allowed.

  Added for this proof:
  - `src/controls.tsx`: nsh/base Switch, Checkbox, Slider, Select, a heading, a button, password
    and multi-line Inputs, a live region, and a 30-row Scroll;
  - `src/scroll.tsx`: a 1,000-row List, and a 50-row Scroll nested in a 40-row Scroll;
  - `src/fields.tsx`: N Inputs, or N drawn boxes;
  - `DEMO_TASK_FIELD=0` in the task list;
  - `app-minimal/`: a label and a button.
- **Telemetry and updates.**
  - The CLI sends no telemetry and has no automatic update check. `nsh upgrade` runs only when
    asked; we never ran it.
  - The packaged app has an update feed only when `nsh.json` configures one; ours does not.
  - `DO_NOT_TRACK=1` is set anyway.
- **What the system created.** The apps made two empty Metal cache folders in the per-user
  cache directory (`dev.example.nshdemo` and `dev.example.nshmin`, 0 bytes); I deleted them.
  Nothing else was created in the home folder or the Library (checked against snapshots taken
  before the work).

## 2. Accessibility: what macOS sees

### How NSH exposes it (from its source, `crates/nsh-platform-macos/src/access.rs`)

- Every NSH element is an `NshView`, an `NSView`. Its accessibility is set with AppKit's modern
  setters (`setAccessibilityRole:`, `setAccessibilityLabel:`, `setAccessibilityValue:`,
  `setAccessibilityIdentifier:` from `testID`, and so on), from the element's props.
- A view with no role and no label is not an element, so VoiceOver passes through to its
  children.
- Buttons, tabs, checkboxes and similar fold their content into their name.
- The view overrides only these: press, show-menu, increment and decrement (and a generic
  `accessibilityPerformAction:`), `isAccessibilitySelectorAllowed:` (so press and show-menu are
  offered only where they act), the frame (it follows layer transforms), the parent, and table
  and text-span hooks.
- There is no setter override. Values set by a client are not passed to the app.
- A scroll view is an `AXScrollArea` with an `NshAccessibilityScrollBar` child. That child is
  read-only: it gives a value from 0 to 1 and posts value-changed as the view scrolls.
- Its children are given in reading order.
- Live regions and alerts are announced with `AXAnnouncementRequested`. Focus moves post
  `AXLayoutChanged` with the focused element. `AXSelectedChildrenChanged` is posted on selection.
- The text inputs are AppKit fields (section 3). The field, or its cell, is the element; the
  NSH view around it is not.
- The tree is not lazy. Setting `AXManualAccessibility` changed nothing, because the tree is
  there from the first frame. Rune's AccessKit adapter, by contrast, builds its tree only when
  asked.

### How the dumps were made

- **`dev/axinject`**, a library inserted with `DYLD_INSERT_LIBRARIES` into the packaged app.
  The app is not ours to link into, and it is ad hoc signed, so the library loads. It runs only
  in that process. It does three things:
  - it makes the app a background app (`AXI_BACKGROUND=1`, the policy NSH's own test host uses)
    or a regular app that never activates (`AXI_INACTIVE=1`);
  - it waits for the first frame, then runs the self-test (`lib.rs`, `selftest_steps`);
  - it quits the app.
- **Two walks of every screen:**
  - `ax-<screen>.txt/json`: the Rune job's walker (`axdump.rs`, copied unchanged). It asks the
    old attribute API first, as it did for Rune.
  - `axm-<screen>.txt/json`: a walk through the method-based protocol (`axmethod.rs`):
    `accessibilityRole`, `accessibilityChildren`, `isAccessibilityElement` and the rest. It
    flattens non-element views, as AppKit does for a client.

  The output format is the same as the Rune job's.
- **Why two walks.** Through the attribute API, every NSH view answers `AXUnknown` and ignored.
  Only AppKit's own cells and the title-bar buttons come out (8 lines on Basics). Through the
  methods, the full tree comes out (109 lines on Basics).
  - `dev/swift/legacyprobe.swift` shows the cause. Two plain `NSView`s, configured with the
    modern setters, one with NSH's override of `accessibilityAttributeValue:` and one without.
    Both answer the old API, inside the process, with `AXUnknown`, nil and ignored. Both answer
    the methods with `AXButton`.
  - So this is AppKit's behaviour for modern-API views, not something NSH breaks.
  - The method walk is the one that matches what VoiceOver should see (inferred; see "What
    could not be checked").
- **Notifications:** `dev/axnotify/axnotify.m` (the Rune job's) interposes
  `NSAccessibilityPostNotification` and `...WithUserInfo`.
- **From outside**, through the system accessibility API. The terminal is trusted
  (`AXIsProcessTrusted() = true`, read without prompting).
  - `dev/ax-external.sh` (the Rune job's `axdump-external`) and `dev/axnotify/axserver.m`, an
    inserted library that asks the server about its own process.
  - Results: as a regular inactive app, the window was on a Space that was not active, and
    `AXWindows` was empty. As a background or accessory app, the server answered
    `AXApplication` for the window and for every child, recursively.
  - A plain AppKit window (`dev/swift/plainwindow.swift`) gave exactly the same results, so
    this is the machine's situation (the window is never on the visible Space), not NSH. See
    `results/ax-external/` and `results/ax-server/`.

### Side by side: NSH, Rune and plain AppKit

The NSH column is the method walk (`results/selftest/axm-*.txt`) and the actions called on it
(`selftest.json`). The Rune and AppKit columns are the Rune job's, from its README and dumps.
The AppKit reference dump is copied here as
`results/selftest/ax-appkit-reference-from-rune-job.txt`.

| Element | NSH 0.9.0 | Rune (drawn, as shipped) | Plain AppKit (reference) | Gap, and whose code closes it |
|---|---|---|---|---|
| Button | `AXButton`, label, Press (works), id from `testID` | `AXButton`, title, Press, id | `AXButton`, title, Press | None |
| Tabs | `AXTabGroup` of `AXRadioButton`/`AXTabButton`, label, Press (works), id; the current tab has `AXSelected` 1, but **no `AXValue`** (AppKit's tab buttons, and Rune's, give 0/1 as the value, which is what VoiceOver reads as "selected") | `AXRadioButton`/`AXTabButton`, value 0/1, Press, id | – | NSH, small: also give the state as `AXValue` (its `access.rs`); check with VoiceOver first |
| Heading | `AXHeading`, text as value, id. Level not seen | `AXHeading`, level as value | – | NSH (level), small |
| Checkbox | `AXCheckBox`, label, value 0/1, Press (toggled the state), id | – | – | None |
| Switch | `AXCheckBox`/`AXSwitch`, role description "switch", value 0/1, Press (toggled), id | `AXCheckBox`/`AXSwitch`, value, Press, id | `AXButton`/`AXSwitch`, value, Press | None |
| Slider | `AXSlider`, label, value, min and max, Increment (40 → 41, state updated) and Decrement. **Value not settable** (`setAccessibilityValue:` not allowed). **No id** (`testID` on a wrapper) | `AXSlider`, value, Increment/Decrement, id; value not settable | `AXSlider`, value **settable**, Increment/Decrement, value-indicator child | NSH: settable value; `testID` onto the element (nsh/base Slider) |
| Pop-up / select | `AXComboBox`, label, value, children "Medium" and "▾" as static text; Press opens an `NshPopupPanel` window (`AXWindow`/`AXSystemDialog`) with an `AXList` of options, each a static text with Press. Picking "Large" worked. **No ShowMenu, no id, wrong role** | An `AXButton` stand-in (no pop-up role) | `AXPopUpButton`, value, ShowMenu, Press | NSH: role `AXPopUpButton`, or a real menu, ShowMenu, option roles (`AXMenuItem` or `AXStaticText` with selection), `testID` |
| Single-line field | AppKit `AXTextField` (`NshFieldCell`), label, value, settable Value and Focused, 9 parameterised attributes, ShowMenu. **No Confirm.** In place. **No id** (`testID` on the NSH wrapper). Set value: the field changed, the **app's state did not** until the next keystroke. Set selected range (2,3): worked. Typing through the field editor and Return (`doCommandBySelector:`) worked: the task was added | `AXTextField`, settable Value/Focused/SelectedTextRange, 8 parameterised, Press, id | `AXTextField`, ShowMenu, Confirm, settable also SelectedText and VisibleCharacterRange, 9 parameterised | NSH: `testID` onto the field; tell the app about a value set by accessibility; Confirm |
| Password field | `AXTextField`/`AXSecureTextField` (`NshSecureFieldCell`), value as private-use bullet characters (AppKit's own), settable Value and Focused, 1 parameterised attribute, ShowMenu. No id | the same as AppKit, no value | the same | NSH: `testID` |
| Multi-line field | `AXTextArea` (`NshTextView`) in AppKit's `AXScrollArea` (page scrolling actions), settable Focused, Value, SelectedText, SelectedTextRange(s), VisibleCharacterRange, 10 parameterised attributes. No id | `AXTextArea`, the same set | `AXTextArea` in `AXScrollArea`, 10 parameterised | NSH: `testID` |
| Status line (polite live region) | `AXStaticText` with its text, id. **No announcement was logged** when it changed, though the code posts one | `AXGroup`/`AXApplicationStatus` with title, `AXAnnouncementRequested` seen | – | NSH: find why (our usage, or the batch path) |
| Task list rows | Flat inside the list's `AXScrollArea`: per row an `AXCheckBox` ("Done: …", value, Press, id), an `AXStaticText` (the title) and an `AXButton` ("Delete …", id). The row view (`task-N`) has no role, so it is not an element and adds no noise. No row grouping | an `AXGroup` per row with id, no label, texts as children | (`NSTableView` would give rows) | NSH or the app: `role="row"` or a group label per row would group them; a table role exists (`access/table.rs`) |
| 10,000-row virtualised list | `AXScrollArea` with the 76 mounted rows (`AXStaticText` "Row 1" …) and a scroll bar. **No row count.** **No ScrollToVisible, no ScrollDownByPage, scroll bar not settable**: nothing reached the rows below | `AXList`, mounted rows only, no row count; scroll-to-visible worked (72 → 120 rows) | `NSTableView`: rows, count | NSH: scroll actions on `AXScrollArea`, scroll-to-visible on children, a row count for lists |
| Scroll view | `AXScrollArea`, children in reading order, a read-only `AXScrollBar` (value 0 to 1, value-changed notifications) | `AXScrollArea`, ScrollUp/DownByPage | `AXScrollArea` with scroll bars (settable value) | NSH: page actions, a settable bar |
| Static text | `AXStaticText`, value; no parameterised text attributes on drawn text (a `text_spans` hook exists for links) | `AXStaticText`, long text | `AXStaticText`, 9 or 10 parameterised | NSH, for selectable text |
| Layout wrappers | Not elements: no noise | React `<view>` became `AXGroup`s with generated ids: noisy | – | – |
| Order | Visual order, with AppKit fields in place (frames checked: top to bottom) | Drawn elements in order; hosted AppKit fields **appended** after all of Rune's | – | Rune (its AccessKit fork) |
| `testID` → identifier | Yes, on every NSH element with a role. Lost on base Input, Slider and Select | Yes (`key`) | – | NSH (nsh/base) |
| Focus | `setAccessibilityFocused:` is allowed on NSH views; setting it flipped `AXFocused` but NSH focus did not visibly move (the first responder stays NSH's root, which tracks its own focus). On the AppKit field, setting `AXFocused` was accepted; the window's focused element stayed the window (the app was never active) | Rune focus moved to the field | AppKit | NSH: map `setAccessibilityFocused:` to its focus. Recheck with VoiceOver |
| Notifications in one self-test | 3 in all: `AXValueChanged` ×2 (scroll bar), `AXSelectedChildrenChanged` ×1 (tab change). No focus, value or layout notifications for our presses | 703 (636 destroyed, 53 value changed, 6 announcements…) | – | NSH: value-changed on checkbox, switch and slider values; announcements (above) |

How TSX props map (from the source and the dumps):

| Prop | Becomes |
|---|---|
| `role="button"`, `"checkbox"`, `"switch"`, `"header"`, `"tab"` | `AXButton`, `AXCheckBox`, `AXCheckBox`/`AXSwitch`, `AXHeading`, `AXRadioButton`/`AXTabButton` |
| `accessibilityLabel` | `AXDescription` (the label) |
| `accessibilityState={{ checked }}` | `AXValue` 0/1 |
| `testID` | `AXIdentifier` (when the view is an element) |
| `accessibilityLiveRegion` | an `AXAnnouncementRequested` on text change (code; not seen in our run) |
| `accessibilityActions` | custom actions; `increment` and `decrement` become `AXIncrement`/`AXDecrement` |
| `accessibilityElementsHidden`, `visibility: hidden` | removed from the tree |

Where the gaps would be closed:
- All the NSH gaps above are in `crates/nsh-platform-macos/src/access.rs`, its `access/`
  folder, `view.rs` and nsh/base.
- NSH's `CONTRIBUTING.md` puts "bug fixes" and "refinements of existing behavior: … better
  input, focus and accessibility" first in what it accepts, with **no prior issue needed**.
- Its conditions:
  - one PR that does one thing, in the existing style, with tests passing;
  - read its `AGENTS.md` and `docs/dev` page first;
  - behaviour must follow the platforms;
  - new public API or dependencies are checked against its scope rules first;
  - a new feature needs a maintainer's agreement on an issue first.

  Accessibility fixes fit the first category.

## 3. Text fields

- **Real AppKit classes, seen in the running app** (`results/selftest/views-*.txt`):
  - single-line: `NshView` › `NshInputPad` › `NshTextField` (an `NSTextField` subclass, cell
    `NshFieldCell`);
  - password: `NshSecureTextField` (an `NSSecureTextField` subclass, `NshSecureFieldCell`);
  - multi-line: `NSScrollView` › `NshTextView` (an `NSTextView` subclass).
  - While editing, the first responder is NSH's per-window field editor, `NshFieldEditor`.
- **In the accessibility tree:** in place, in order, between the label and the next control.
  Rune appends its hosted fields at the end of the window.
- **System text services, from the code** (`crates/nsh-platform-macos/src/text_input.rs`):
  - input methods: marked text is followed, and NSH's delegate takes over only Return, Tab,
    Escape and Up and Down. The RTL field took Hebrew typed in-process;
  - dictation, the Services menu (`setServicesMenu`), and the system's context menu on fields
    are all AppKit's own; NSH keeps them;
  - spell checking, autocorrection and substitutions are set only on the multi-line view,
    following `autoCorrect` (default on). Single-line fields keep AppKit's defaults;
  - Writing Tools is not mentioned anywhere: the fields get whatever AppKit gives an
    `NSTextView` or field editor by default;
  - **password AutoFill:** no content type is set. `autoComplete="current-password"` is not read
    on macOS, so AutoFill is not offered on purpose;
  - undo is AppKit's undo manager. The Edit menu holds Undo, Redo, Cut, Copy, Paste and Select
    All.
- **Cost** (`footprint`, 3 runs, median; 1 MB resolution):
  - task list with its field 33 MB, without it (a drawn box) 32 MB;
  - Fields screen: 20 AppKit fields 24 MB against 20 drawn boxes 27 MB; 200 fields 30 MB against
    200 boxes 31 MB;
  - so an AppKit field costs about 30 KB, no more than an NSH-drawn box with a text. Rune's
    hosted field cost about 1.7 MB and a thread or more each.
  - Caveat: none of the fields was focused, so they share the window's one field editor, and the
    windows were off screen.

## 4. Scrolling

From `crates/nsh-platform-macos/src/scroll.rs` and `input.rs` (NSH 0.9.0):
- **Model.** NSH does not use `NSScrollView`. Each scroll view is an `NshView` with its own
  offset.
  - While moving, the offset is shown through the layer's `sublayerTransform`, and it is
    committed to the bounds 140 ms after the last move.
  - Moves are driven by the display's frames. NSH's own test says: "the screen must be
    unlocked".
- **Fingers.** Content follows the fingers 1:1. Past an edge, it shows a twentieth of the
  fingers' travel (`STRETCH = 20`). NSH measured `NSScrollView` showing 15 pt for 300 pt past
  the top.
- **Glide.** When AppKit's momentum begins (within `MOMENTUM_WAIT = 100 ms` of the fingers
  lifting), NSH runs its own glide at the fingers' speed, on AppKit's curve:
  - duration `cbrt(v / 4)` s (`GLIDE_SCALE = 4`);
  - distance `v·T/4`;
  - position `from + d·(1 − (1 − t/T)^4)`.

  The momentum events themselves only start and stop it. A touch (momentum ended) stops it
  where it is.
- **Velocity.** Events within 2 ms are merged (`SPEED_MERGE`). The speed starts over after a
  200 ms gap (`SPEED_RESET`). Each event keeps 20 % of the speed so far (`SPEED_KEEP = 0.2`).
  There is no minimum or maximum.
- **Edge.** A glide that reaches an edge, or fingers that let go while stretched, become a
  spring: `x(t) = (x0 + 0.31·v·t)·e^(−t/80 ms)` (`BOUNCE_SPEED`, `BOUNCE_TIME`). It ends within
  0.5 pt. The momentum events after that move nothing, as in AppKit.
  - NSH's source records its own `NSScrollView` measurement: run into the top at 12.8 pt/ms, it
    went 114 pt past, out in about 70 ms, back to a tenth by 390 ms, and within a point by 580
    to 630 ms.
  - The formula gives 117 pt and 0.63 s.
- **Wheel mouse.** A line is 10 pt (`WHEEL_LINE`), eased over 100 to 200 ms. No bounce.
- **Keyboard.** A line is 40 pt; a page is 0.875 of the view.
- **Nested views.** The innermost view under the pointer takes the whole gesture; there is no
  hand-over mid-gesture. The wheel latches for 200 ms.
- **Scroll bar.** Drawn by NSH (6 pt). It follows `NSScroller.preferredScrollerStyle`.

**The curve.**
- `dev/axinject/src/scrolltrace.rs` feeds NSH's list, in-process, the way NSH's own
  `momentum_bounce` test does: scroll `NSEvent`s built from `CGEvent`s and handed to the window
  and the view, never posted to the system.
- It ran: the events reached NSH's root view. But the list did not move by a point, in either
  window mode (`results/scroll/trace-attempt.json`). Its moves run on the display's frames, and
  the window was never on the visible Space.
- So the NSH curve in `results/scroll/trace.svg` is **computed** from the constants above
  (`dev/scroll_curves.py`, `trace-nsh-model.json`). It sits next to Rune's measured
  bounce-mode trace, copied from the Rune job as `trace-rune-bounce.json`.

![scroll curves](results/scroll/trace.svg)

- **Rune's gesture** (a 120-pt pull at the top, then 0.6 s of momentum):
  - Rune's bounce mode stretched to 122 pt and stayed out for the whole momentum phase.
  - NSH's model shows 6 pt during the pull, swings to about 13 pt, and is back within 1 pt by
    0.53 s, ignoring the rest of the momentum.
- **A flick into the top at 12.8 pt/ms:** NSH's model goes 117 pt past and back within 1 pt at
  0.63 s. This matches the `NSScrollView` points NSH reports.
- These are NSH's design and its own claims, not our measurement. Feel it by hand:
  `dev/run.sh scroll`.

## 5. Numbers

Same method as the Rune job (`dev/measure.py`, adapted). `footprint`'s `phys_footprint`, three
runs, minimum / median. Load average 1.4 to 3.8 (Rune's runs: 4 to 18). Window 1000x760, opened
as a regular app that never activates. Every run had our inserted library loaded; it does no
work in this mode.

| | NSH 0.9.0 | Rune (Rune job) |
|---|---|---|
| Minimal app, footprint | 20 / 20 MB (RSS 92 / 95 MB), 11 to 12 threads; IOSurface 0.5 MB, peak 21 MB | 49 / 52 MB (RSS 82 / 86 MB), 8 threads; IOSurface 23 MB |
| Task list, 1,000 rows, footprint | 33 / 33 MB (RSS 148 MB), 13 threads; IOSurface 6.5 MB dirty + 33 MB purgeable, peak 70 MB | 67 / 71 MB (RSS 110 MB), 9 threads; IOSurface 23 MB, peak 111 MB |
| Task list without its text field | 32 / 32 MB | (Rune-drawn fields) 67 / 71 MB; with 3 hosted AppKit fields 72 / 77 MB |
| 2nd and 3rd instance | each the same as the first (20 MB; 33 MB) | each the same as the first |
| CPU to first frame, minimal | 116 / 117 ms (wall 147 / 156 ms) | 64 / 93 ms (wall 97 / 116 ms) |
| CPU to first frame, task list | 135 / 135 ms (wall 156 / 158 ms) | 73 / 109 ms (wall 87 / 131 ms) |
| Idle | 0.0 % CPU, 0.0 wake-ups/s (both apps) | 0.0 %, 0 to 0.3 wake-ups/s |
| AppKit text field, each | about 30 KB | about 1.7 MB |
| Frame rates, row change, animation, scroll | not measured: window not visible | not measured, same reason |
| Executable | 18.2 MB (minimal) / 18.7 MB (demo), stripped | 37.7 MB |
| Cold build | about 3 min (4 jobs) | 10 min 26 s |

Reading it:
- **Footprint is not the same thing on both sides.**
  - Rune keeps its Metal drawables (23 MB of IOSurface) while hidden.
  - AppKit made NSH's window surfaces purgeable while the window was hidden. The task list's
    peak of 70 MB shows what it held while drawing.
  - Without IOSurface, NSH is about 20 and 27 MB, against Rune's 26 to 29 and 44 to 48 MB. On
    screen, both will hold their window surfaces.
- **RSS is higher for NSH**: 92 to 148 MB. RSS counts the shared AppKit and system framework
  pages that NSH maps, which the footprint does not.
- **First frame is measured at a different point.**
  - Rune's is its first encoded frame.
  - NSH has no frame log, so ours is the first main-loop pass, after Core Animation's commit, at
    which a window holds mounted NSH views (`AXI_FIRST_FRAME` in `lib.rs`). That is the commit
    of the first frame with content.
  - NSH does more before it: QuickJS start-up and the bytecode run. The 50 ms or so over Rune
    was not traced.

## 6. By hand

`dev/run.sh` builds if needed and launches with relative paths and the contained environment:

| Command | What |
|---|---|
| `dev/run.sh` | the demo, Basics (counter, AppKit field, 10,000-row list) |
| `dev/run.sh tasks` | the SQLite task list |
| `dev/run.sh text` | RTL and LTR AppKit fields |
| `dev/run.sh controls` | heading, switch, checkbox, slider, select, button, password, notes, live region, 30-row scroll view |
| `dev/run.sh scroll` | 1,000-row list, and a 50-row list nested in a 40-row list: momentum and bounce |
| `dev/run.sh fields [N]` | N AppKit fields (default 20) |
| `dev/run.sh minimal` | the minimal app |
| `dev/run.sh a11y` | the in-process self-test, to `results/selftest/` |
| `dev/run.sh a11y-external` | every screen through the system AX API, to `results/ax-external/` (the window must be on the active Space) |
| `dev/run.sh scroll-trace` | the in-process flick trace, to `results/scroll/` (needs the window on screen) |
| `dev/run.sh measure` | the numbers above, appended to `results/measure.jsonl` |

The plain AppKit scroll reference is the Rune job's `dev/run.sh scroll-appkit`.

Checklist (no setting is changed by our scripts; turn each on yourself and off after):

| Setting | Do | Expect, from the dumps and the code |
|---|---|---|
| VoiceOver | VO-Right through Basics, then Controls | **First, the open question:** do the NSH controls read with their roles and labels ("Increment, button"), or as nothing? If they read, the method protocol is what VoiceOver gets, and the side-by-side table holds. Tabs read as tabs; listen for "selected" on the current one (NSH sets `AXSelected`, not `AXValue`). The Name field is read in place, between its heading and "Upper" |
| VoiceOver, select | VO-Space on "Size" | Read as "combo box", not "pop-up button". A separate panel opens; check that VoiceOver moves into it and that VO-Space on "Large" picks it |
| VoiceOver, long list | In the 10,000-row list, VO-Right past the last visible row | Expected gap: VoiceOver cannot scroll the list to reach further rows (no scroll actions). Compare with Rune, where scroll-to-visible worked |
| VoiceOver, live region | Controls: press "Press me", toggle the switch | Is the status line announced? Our log saw no announcement |
| VoiceOver, text | In each field: VO-Shift-Down, arrows, word and line echo | AppKit's own behaviour (real AppKit fields) |
| Voice Control | "Show names", "Show numbers", "click Increment", "type hello" in Name | Names come from the labels. Dictation goes into the AppKit field directly |
| Full Keyboard Access | Tab around Controls | NSH's own focus order; the AppKit fields take Tab through NSH's delegate |
| Dictation, input method | Dictate into Notes; type Japanese or Hebrew into Name and the RTL field | AppKit's marked text and dictation, unchanged by NSH |
| Writing Tools, Services, spelling | Select text in Notes, right-click | AppKit's menu, with Services; spelling underlines in Notes only |
| Password AutoFill | Click the password field | No AutoFill offer expected (no content type is set) |
| Bounce | `dev/run.sh scroll`: flick into the top and the bottom; pull past the top and hold; flick, then touch to catch; the nested list | About a twentieth of the pull shows. A flick bounces once, short (about 0.6 s), and ignores the rest of the momentum. A touch stops a glide. The inner list keeps the whole gesture: no hand-over to the outer list mid-gesture. Compare with `scroll-appkit` (Rune job) |

## Bugs and gaps hit

- **NSH, accessibility:** see the side-by-side table.
  - no scroll actions, no scroll-to-visible, a read-only scroll bar;
  - the select's role, its missing ShowMenu and option roles;
  - the slider's value is not settable;
  - `testID` is lost on base Input, Slider and Select;
  - a value set through accessibility on a text field does not reach the app's `onChange`;
  - the tab's selected state is `AXSelected` only, not `AXValue`;
  - no announcement for a polite live region (cause not found);
  - no value-changed notifications for checkbox, switch and slider;
  - focus set by accessibility does not move NSH's focus.
- **NSH, packaging:** `rust-objcopy` aborted while stripping (SIGABRT: it could not find
  `libLLVM.dylib`). That is because we use the toolchain without rustup's proxy;
  `DYLD_FALLBACK_LIBRARY_PATH` fixes it (`dev/build.sh`). The latest demo build came out
  stripped.
- **NSH, windows:** `width` and `height` on `<Window>` are ignored on macOS; `defaultSize`
  works. NSH also keeps a hidden 1200x832 host window beside the app's window.
- **Ours:** the first selftest pressed Return with `insertNewline:` directly, which bypasses the
  field's delegate. `doCommandBySelector:` (what key handling calls) is right, and the task was
  added.

## What could not be checked, and why

- **What VoiceOver gets: the attribute or the method view.** The dumps from outside could not
  see the window.
  - As a regular inactive app, the window was on a Space that was not active, and `AXWindows` was empty.
  - As a background or accessory app, the server resolved the window to the application,
    recursively.
  - A plain AppKit window behaved the same, so this is the machine's situation.
  - Making the window active or putting it on the visible Space would have taken the focus or
    the screen from the owner, so it was not done. It needs VoiceOver by hand, or an external
    dump with the window visible (`dev/run.sh a11y-external`).
- **NSH's measured scroll curve, frame rates, and anything that needs frames.** The window was
  never on screen. The scroll curve is computed instead.
- **Live-region announcements and focus notifications.** Not seen. Whether VoiceOver hears
  them is a by-hand check.
- **Writing Tools, dictation, the Services menu, spelling and AutoFill in practice.** These were
  read from the code only. They need the window, the keyboard and system features turned on.
- **`nsh dev` hot reload on macOS.** Not tried.

## Left on disk outside this worktree

Everything is under the main checkout's gitignored `build/macos-nsh/`: 3.5 GB in all.
- `target/` 2.4 GB: cargo output, the runners and our inserted library.
- `cargo/` 431 MB: the crates.io registry.
- `nsh/` 258 MB: the CLI and its prebuilt macOS runtime.
- `swift-cache/` 197 MB.
- `dl/` 141 MB: the two tarballs.
- `nsh-src/` 86 MB.
- `out/` 18 MB and `out-minimal/` 22 MB: the packaged apps.
- Small: `run/`, `scratch/` (copies of the Rune and kit-nsh spikes), `bin/`, logs and the home
  snapshots.

The Rune job's toolchain under `build/macos-rune/` was only read. Nothing remains in the home
folder or the Library: the two empty Metal cache folders the system created were deleted.
