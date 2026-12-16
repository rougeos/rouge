# macOS tests in a VM: Rune (with our React layer) and Native Shell

These are the tests the earlier macOS jobs could not run on the owner's Mac (spec 02, sections
10.23 and 10.25; branches `spike/macos-rune`, `spike/macos-nsh` and `spike/react-rune`). They need
a visible window, input sent through the system, the accessibility tree read from another process,
VoiceOver switched on and read, measured scroll curves, frame rates, and hot reload.

They ran on **the macOS test VM** on 2026-12-15:

- macOS 27, 6 cores, 24 GB of memory;
- one 1920x1200 display at 60 Hz;
- Apple's paravirtual Metal device, **not a real GPU**.

The code came from the public repository:

- the Rune demo and the AppKit reference at `spike/macos-rune`;
- the React demo on Rune at the revision `react/setup.sh` pins (`spike/react-rune`);
- Native Shell 0.9.0 with its demo at `spike/macos-nsh`.

Nothing in Rune, Native Shell or the demos was changed. One opt-in switch was added to the AppKit
reference, in `dev/patches/axref-stay.patch`: with `AXREF_STAY=1` its window stays open as a
normal app.

Five apps are compared throughout:

- **Rune**: Rune's own drawn controls.
- **Hosted**: Rune with hosted AppKit fields and controls (`NSTextField`, `NSSecureTextField`,
  `NSTextView`, `NSButton`, `NSSlider`, `NSPopUpButton`).
- **React**: the React demo on Rune.
- **NSH**: the Native Shell demo.
- **AppKit**: the plain AppKit reference (`axref`).

## How each claim was checked

Every claim carries one of these marks.

| Mark | What it means |
| --- | --- |
| **[heard]** | VoiceOver was on. Its caption panel, which shows the text it speaks, was captured as an image of that panel only and read. |
| **[outside]** | Read or done through the system accessibility API from another process. This is the path VoiceOver and other assistive tools use. |
| **[keys]** | Real keyboard, mouse or scroll events were posted through the system (CGEvent at the HID level). The result was read from outside or seen in an image. |
| **[seen]** | An image of our window, or of the system panel attached to it. |
| **[in-process]** | Only from inside the app: the earlier jobs' dumps, or Rune's inspect socket. |
| **[code]** | Read from source, not observed. |

## Verdict

### Text (D53)

**Native Shell is clearly ahead on macOS, because its fields are real AppKit text views.**

**Native Shell** [keys] [outside] [seen]:

- These all behaved exactly like the AppKit reference: typing, Shift+arrow selection, Option and
  Command word and line movement, undo and redo, and copy, cut and paste.
- Its right-click menu is the full system menu: Look Up, Translate, Spelling, Substitutions,
  Transformations, Speech, AutoFill and Services.
- Japanese input committed real kanji.
- Its secure field switches on secure input.

**Rune's own field, which React shares** [keys] [outside] [seen]:

- Its text engine gets the basics right: typing, undo and redo, and copy, cut and paste.
- Pinyin composes inline, with the candidate bar right under the caret.
- It also has six defects, each reproducible below:
  - Japanese commits nothing.
  - Return inserts no line break in the multi-line field.
  - Command-Right with a selection goes to the selection's end, not the line's end.
  - Option-Left with a selection does not move to the word start.
  - Press-and-hold types a row of repeated letters before the accent.
  - The right-click menu is Cut, Copy and Paste only: no Look Up, Services or spelling.

**Hosted AppKit field in Rune** [keys] [outside] [seen]:

- It edits correctly.
- But Command-Z does nothing in it, and Japanese input came out garbled.

### Accessibility (D56)

**Mixed. Neither framework is clean.**

**Native Shell** [heard] [outside]:

- What VoiceOver says sounds like a native app: "switch", "40, Volume, slider", "Medium, Size,
  combo box", and the secure text field announced as such.
- An outside client sees real AppKit roles. The earlier in-process "unknown" result was an
  artifact of the attribute interface.
- It has four gaps:
  - No value-change notifications reach an outside observer.
  - Its slider value cannot be set from outside.
  - Setting a field's value from outside does not reach the app's state.
  - VoiceOver cannot reach list rows that are not mounted: it stops at Row 76 of 10,000.

**Rune** [heard] [outside]:

- Rune's tree is complete for an outside client on the first query, about 0.3 s after launch.
- Focus and value notifications arrive.
- Text attributes and selection work from outside.
- Tab buttons are announced with their position ("Tasks, tab, 2 of 8"); NSH gives no position.
- **React on Rune** let VoiceOver walk into rows that had not been mounted.
- It has five gaps:
  - Rune's own big list traps VoiceOver on "Row 00000".
  - The slider is announced as a "circular slider".
  - Setting the slider value from outside is accepted but ignored.
  - Hosted AppKit controls are read as "(none)" at their place in the order and appear at the end
    of the tree.
  - With Full Keyboard Access off, Tab never leaves the first field.

### Performance

On this paravirtual GPU, both frameworks hold about 60 fps for animation with backdrop blur, at
1000x760 and at full screen.

- **Native Shell** spends less CPU in its own process. It spends more in the window server,
  because Core Animation does its work there.
- **Rune** is at 0% CPU when idle; NSH is at 1.4%.
- These figures compare the two frameworks with each other on this machine. They say nothing
  about a real GPU.

### Hot reload

- **React on Rune**: an edit is on screen in 50–100 ms, with state kept for class and handler
  edits.
- **Native Shell (`nsh dev`)**: it rebuilt every edit in 5–16 ms and reported "1 device", but the
  running window never showed the edit. It did not show after a remount either (switching tabs
  away and back), nor when the edit was in the root `App.tsx` (three runs each).

## Steps and evidence

| Step | Status | Evidence |
| --- | --- | --- |
| 0. Set up and build | Done. Build times on the VM with 6 jobs: our tools 13 s, Rune workspace 191 s, Native Shell 286 s (and `nsh dev` built its SQLite crate again in 70 s), React 127 s, AppKit reference 17 s. | `dev/vm-setup.sh`, `dev/vm-env.sh` |
| 1. Outside accessibility tree | Done for all five apps | `results/ax-outside/` |
| 2. VoiceOver | Done: fixed route plus interaction sequences, five apps | `results/voiceover/vo/*/sheet-*.jpg` (route), `results/voiceover/vo-seq/s1,s2/*/` (sequences) |
| 3. Keyboard and text | Done. One gap: emoji insertion could not be automated. | `results/keyboard/`, `results/text/`, `results/ime/`, `results/ime2/` |
| 4. Scrolling | Done: three gestures × four apps × three runs, plus a wheel notch, Page Down, arrow keys and the nested list | `results/scroll/` (SVG plots, `summary.md`), `results/scroll-rune/`, `results/nested/` |
| 5. Frame rates and CPU | Done | `results/perf/perf.jsonl`, `results/perf/perf2.jsonl` |
| 6. Hosted fields, re-checked visibly | Done | `results/hosted/` |
| 7. Hot reload | Done, including the NSH remount follow-up | `results/hmr/` |

How VoiceOver's speech was read: its AppleScript interface would have needed the "Allow VoiceOver
to be controlled with AppleScript" setting, which is a security setting, so it was not used.
Instead, after each VoiceOver command, its caption panel was captured as an image of that panel's
window only (`screencapture -l<window id>`), and the captures were stacked into sheets. On-device
text recognition does not work in this VM, so the sheets were read by eye.

## 1. The outside accessibility tree

Tools: `dev/ax-outside.sh`, `ax-latency.sh`, `ax-actions.sh`, `ax-notify.sh`, all built on `vmt`
(`dev/swift/vmt.swift`).

### Does Rune's lazily built tree appear for an outside client, and how soon?

**Yes, and it is complete on the first query** [outside]. From launch, the window and its full
content appear together:

| App | Time to window and content | Lines in the dump |
| --- | --- | --- |
| Rune | 0.30–0.34 s | 27 |
| React | 0.33–0.35 s | 38 |
| NSH | 0.39–0.40 s | 111 |
| AppKit | 0.29–0.33 s | 20 |

Each figure is three runs, in `results/ax-outside/latency.txt`.

**But Rune's frames go stale while things move.** During a scroll or an animation, the positions
Rune reports lag by 0.25–1.25 s. A hosted field's placeholder frame lags one change behind.

### Where do hosted AppKit fields appear?

- They are appended **at the end** of the window's children, as real AppKit elements with their
  identifiers.
- At their place in the order, Rune leaves an empty group, which VoiceOver reads as "(none)"
  [heard].
- Typing in the hosted field updates the Rune field that shares its state [keys] [outside].
- Setting `AXValue` on the hosted `NSTextField` from outside changes the AppKit field, but **not**
  the Rune state behind it.

### Are Native Shell's views exposed with their real roles?

**Yes** [outside]. An outside client sees:

- `AXRadioButton/AXTabButton` for tabs;
- `AXCheckBox/AXSwitch` for the switch;
- `AXSlider`, `AXComboBox`, `AXTextField/AXSecureTextField` and `AXTextArea`;
- `AXScrollArea` for lists.

The in-process "unknown and ignored" result came from the attribute interface, not from what
clients see.

### Identifiers, values, actions and text attributes from outside

| Action | Rune | Hosted | React | NSH | AppKit |
| --- | --- | --- | --- | --- | --- |
| Identifiers | yes | yes | yes | yes (`testID`) | yes |
| Press a button or switch | works | works | works (`Count: 1`) | works | works |
| Increment a slider | works (40→45) | works | — | works (40→41) | works |
| Set a slider value | **reports success, value unchanged** | works (→70) | — | **not settable** | works |
| Set a text value | works, reaches state | AppKit field changes, **Rune state does not** | works, derived text updates | value changes, **derived "Upper" text does not** | works |
| Set a selection | works | not settable when unfocused | works | **not settable** | works |
| `AXStringForRange`, `AXBoundsForRange`, `AXRangeForPosition` | all work | — | — | — | work |
| Set focus | works | works | works | works | works |
| Scroll to visible (big list) | works: mounts more rows (72 → 120) | — | returned success | no such action; 76 rows mounted | — |
| Secure field value set | — | — | — | returns empty (correct for a secure field) | — |

Every Rune node reports `Focused` and `Value` as settable and nine parameterised attributes, even
on static text. This is harmless but noisy. The details are in `results/ax-outside/actions-*.txt`.

### Notifications to an outside observer, app active

From `results/ax-outside/notify-*.txt`:

- **Rune and React**: focus changes, value changes (from typing and from a checkbox press),
  selected-text changes, and title changes all arrive. Rune posts `AXValueChanged` **twice per
  keystroke**.
- **NSH**: focus changes arrive. **No value change** arrived for a checkbox press or for typing.
- **AppKit**: focus and value changes arrive.

## 2. VoiceOver, heard

VoiceOver was switched on with Fn-Cmd-F5, and its first-run welcome panel was answered with "Use
VoiceOver". Each app was walked with VO-Right (Control-Option-Right) and the interact, activate
and increment commands.

| Element | Rune | Hosted | React | NSH | AppKit |
| --- | --- | --- | --- | --- | --- |
| Tab bar | "Tasks, tab, 2 of 8" | same as Rune | "…, tab, n of 6" | "basics, tab" (lowercase label, no position) | — |
| Counter | "Count: 0, group" | — | "Count: 1" after activating "+" | number read as static text | — |
| Task row and checkbox | reached by interact; activate gives "checked" | — | row "Item N value, group"; interact goes in, but **activate did not toggle** | rows inside "scroll area" need interact; activate gives "checked" | — |
| Text field echo while typing | "selection replaced h", "hi", "x" | "texth", "texthi" (word echo) | "selection replaced q", "qr" | not captured | "shareh" (word echo) |
| Switch | toggles; "off, Rune switch" | — | — | "on" | — |
| Slider | "**circular slider**"; after interact, VO-Up "45%", VO-Down "45%" | VO-Space on the slider gives "45%"; the "Native button" region confused interact | — | "40, Volume, slider"; VO-Up "41", VO-Down "40" | not captured |
| Select or popup | activate cycles the size to Large; no menu opens | — | — | "Medium, Size, combo box"; activate lists Medium and Large | "Medium, pop up button" |
| Button | activate gives presses=1 | — | "+" activate works | — | — |
| Password field | not captured | — | — | "7 characters… secure text field" | announced as secure text field |
| Hosted placeholder | — | "**(none)**" at its place in the order | — | — | — |
| Text tab and big list container | stops on "scroll area" or "list"; needs interact | — | — | needs interact | — |
| Large list, unmounted rows | interact gives "In list Row 00000"; **VO-Right stays on "Row 00000" (stuck)** | — | **reached unmounted rows** (Item 87 from the top) | **stops at Row 76**, the last mounted row | — |

Every entry above is [heard]. The evidence is in `results/voiceover/vo/<app>-<screen>/sheet-*.jpg`
and `results/voiceover/vo-seq/s1,s2/<app>-<screen>/` (`steps.txt` lists the keys behind each
caption).

## 3. Keyboard and text through the system

### Tab order

The evidence is in `results/keyboard/tab-off.txt`, `tab-on.txt` and the `tab3-*.jpg` images.

| App | Full Keyboard Access off | Full Keyboard Access on |
| --- | --- | --- |
| Rune, Tasks | Tab focuses "New task" and **stays there** | tab buttons, then controls |
| Rune, Controls | **no focus at all** | tab buttons, switch, slider |
| Hosted, Text | text fields in order (right-to-left field, input-method field, Rune single, AppKit single, Rune password, AppKit password, Rune multi-line, AppKit multi-line); Shift-Tab goes back correctly | tab buttons first |
| React, Tasks | stays on "New task" | tab buttons; focus ring visible on the tab |
| NSH | tabs through tab buttons, switch and checkbox **even with Full Keyboard Access off** | same |
| AppKit | secure field, then multi-line field (Tab then inserts a tab character, as `NSTextView` does) | same |

Seen in the images:

- NSH draws **no visible focus ring** on its tab buttons.
- Rune's text fields show a caret but no focus ring.
- React's focus ring on tabs is visible.

Full Keyboard Access was switched with `defaults write -g AppleKeyboardUIMode -int 2` and then
removed again. The running apps picked the change up when relaunched.

### Editing keys

All results are [keys] [outside], in `results/text/editing.txt`, `editing-2.txt` and
`editing-3.txt` (the hosted `NSTextView`). The text "hello brave world" was typed, then each key
below was pressed.

| Key or action | Rune (single and multi) | Hosted `NSTextField` and `NSTextView` | React | NSH (single and multi) | AppKit |
| --- | --- | --- | --- | --- | --- |
| Typing | ok | ok | ok | ok (the multi-line field capitalises "Hello") | ok |
| Shift+Left ×3 | ok | ok | ok | ok | ok |
| Option+Left from a selection | **14 (stays at the selection start)** | 12 (word start) | **14** | 12 | 12 |
| Command+Left, Option+Shift+Right | ok | ok | ok | ok | ok |
| Copy, Command+Right, paste | **pastes at 5: Command+Right with a selection goes to the selection end** | correct | **same bug** | correct | correct |
| Undo and redo | ok | **Command-Z does nothing (both views)** | ok | ok | no Edit menu in the reference, so nothing |
| Cut a word, undo the cut | ok | cut ok, **undo does nothing (both views)** | ok | ok | no Edit menu |
| Return in the multi-line field | **inserts nothing** ("line oneline two") | `NSTextView`: new line | — | new line | new line |
| Down from the start of the multi-line field | goes to the end of the text | `NSTextView`: goes to line 2 | — | goes to line 2 | goes to line 2 |
| Secure field, secure input on | yes | yes | — | yes | yes |

The hosted `NSTextView` behaves like the AppKit reference for movement, selection, Return and
copy/cut/paste. Like the hosted `NSTextField`, it has **no undo**. Undo is therefore missing for
every hosted text view in Rune. AppKit's undo needs the window or responder chain to provide an
undo manager and route Command-Z through an Edit menu, and in Rune that path appears absent
[keys, cause not checked].

### Input methods, accents, emoji and the context menu

These were checked with [keys], [outside] and [seen]; images are in `results/ime/` and
`results/ime2/`. Pinyin – Simplified and Japanese Romaji were enabled, selected after clicking
each field, and removed again afterwards.

| Feature | Rune | Hosted | React | NSH | AppKit |
| --- | --- | --- | --- | --- | --- |
| Pinyin "nihao" | inline composition; candidate bar at (572,638), just under the caret at (617,616); commits 你好 | **did not engage** ("nihao") | as Rune; commits 你好 | **did not engage** | **did not engage** |
| Japanese "nihongo" | candidate window shown under the field; **commit is empty** | **garbled**: "g　おnおhいn" | as Rune: **commit empty** | 日本語 shown; committed 日本五 (an extra Space picked a candidate) | 日本語, then 日本ご |
| Press-and-hold "e" | accent panel shown; **repeated e's inserted before é** | é | **same as Rune** | not reached (the field lost focus) | é |
| Emoji picker (Control-Command-Space) | opens, anchored at the caret | opens | opens | opens | opens |
| Emoji insertion | failed everywhere; search plus Return did not insert (automation limit) | failed | failed | failed | failed |
| Right-click menu | Rune's own: Cut, Copy, Paste | system menu: Share, Spelling and Grammar, Substitutions, Speech, AutoFill | Cut, Copy, Paste | system menu with Look Up, Translate, Search With Google, Cut, Copy, Paste, Share, Spelling, Substitutions, Transformations, Speech, AutoFill, Services | system menu |
| Writing Tools in the menu | no | no | no | no | no |

Pinyin did not engage in any field backed by AppKit text, **the AppKit reference included**. This
is very likely how the input source was selected by automation, not a framework defect. Treat
Pinyin in NSH and hosted fields as **not tested**, not as failed.

Writing Tools appeared nowhere, the reference included. The VM probably lacks Apple Intelligence.

Dictation could not be tested: there is no voice input.

## 4. Scrolling, measured

Real scroll events were posted with trackpad phases. The finger phase is began, changed, ended;
the momentum phase is began, changed, ended; the deltas are realistic. Each list's offset was
sampled every frame.

- **AppKit and Native Shell** were sampled through accessibility: a row's position, 270–300 Hz.
- **Rune** was sampled in-app through its inspect socket's tree, 140–180 Hz. Its outside frames go
  stale during motion, as section 1 notes.

The scripts are `dev/scroll-run.sh`, `dev/rune_trace.py` and `dev/scroll_analyze.py`. The plots
show run 1 of 3 for each app; the numbers are means over three runs.

![drag-top](results/scroll/drag-top.svg)
![flick-top](results/scroll/flick-top.svg)
![flick-mid](results/scroll/flick-mid.svg)

**Slow drag past the top, then release:**

| App | Peak overshoot | Settle after release |
| --- | --- | --- |
| AppKit `NSScrollView` | 17 pt | 0.26 s |
| Rune as shipped | 0: a hard stop | — |
| Rune with its own bounce | 92 pt | 0.61 s |
| Native Shell | 12 pt | 0.30 s |

**Flick into the top, at about 12.8 pt/ms:**

| App | Peak overshoot | Reaches the top | Settle after the top |
| --- | --- | --- | --- |
| AppKit | 94 pt | 0.19 s | 0.67 s |
| Rune as shipped | 0: a dead stop | 0.38 s | 0 |
| Rune with its own bounce | 238 pt | 0.36 s | 2.37 s |
| Native Shell | 95 pt | 0.23 s | 0.68 s |

With its bounce on, Rune holds the overshoot until the momentum events end (about 1.8 s), then
springs back in about 0.5 s.

**Flick mid-list, then coast:**

| App | Finger distance | Coast distance | Coast time |
| --- | --- | --- | --- |
| AppKit | 106 pt | 643 pt | 0.73 s |
| Rune as shipped | 0 pt | 1049 pt | 1.39 s |
| Rune with its own bounce | 26 pt | 1069 pt | 1.39 s |
| Native Shell | 30 pt | 686 pt | 0.77 s |

Three things to note:

- **Rune coasts about 1.6× as far and twice as long as AppKit.** Native Shell matches AppKit within
  7%.
- Rune's in-app samples move in steps of about 60–100 ms during momentum. This could be how often
  the tree is refreshed rather than how often frames are drawn; the frame counter shows about
  60 fps during the same flick.
- The synthetic events did produce momentum: AppKit's own curves have the usual shape. So the
  comparison is real, but a human hand on a real trackpad was not measured.

**Wheel, keys and the nested list** ([keys], plus [seen] images in `results/nested/`):

| Input | AppKit | Rune (both modes) | NSH |
| --- | --- | --- | --- |
| One wheel notch | 10 pt, instant | **40 pt, animated over 0.39 s** | 10 pt, instant |
| Page Down | 0 (no key focus in the reference) | 599 pt in 0.25 s | 551 pt in 0.21 s |
| Arrow Down | 0 | 0 | 40 pt in 0.17 s |
| Nested list: 70 wheel notches over the inner list | inner list only; outer did not move | inner list only, reaches its end | inner list only |
| Nested list: a trackpad flick afterwards | inner list moved to its end; outer did not move | the inner list was already at its end, so **the outer list moved 695 pt** | inner list moved to its end; outer did not move |

The nested flick is not like for like. Rune's inner list was already at its end when the flick
began, because its notch is 40 pt. macOS also hands a new gesture to the outer list in that case.
A flick that hits the end mid-gesture did not chain in AppKit or NSH; that case was not tried in
Rune.

## 5. Frame rates and CPU

**Caveat:** this is Apple's paravirtual graphics device in a VM. The figures compare the two
frameworks with each other on this machine. They are not a statement about real GPUs.

**Measurement:**

- App CPU comes from `ps` (10 ms resolution).
- Rune's frames come from its inspect socket's frame counter.
- Native Shell's frame rate comes from its own `NSH_FPS=1` monitor, read through accessibility.
- Native Shell animates with Core Animation, so much of its work happens in the window server.
  The second pass therefore also measures **WindowServer's CPU**.

Results are in `results/perf/perf.jsonl` and `perf2.jsonl`.

| Scenario | Rune | React on Rune | Native Shell |
| --- | --- | --- | --- |
| Animation and backdrop blur, 1000x760 | 60 fps; app 5–9%, WindowServer 7–10% | 60 fps; app 7–8.5%, WindowServer 7–10% | 59 fps; app 2–3%, WindowServer 8–12% |
| Animation and blur, full screen (1920x1130) | 59.5 fps, app 6.5% | 59.6 fps, app 8.3% | 58–59 fps, app 3.0% |
| Rune animation without blur | 60 fps, app 7.7–8% | — | — |
| Spring, pressed through accessibility | 115 frames in 4 s (about 1.9 s of motion at 60 fps); app 3.5%, WindowServer 6–7% | — | monitor 57–60 fps, dips to 28–30, then 12; app 3.5%, WindowServer 5–6% |
| Scroll flick, big list | about 92–95 frames in 2.5 s; app 8.7%, WindowServer 7.5–9.5% | about 95 frames in 3 s; app 9% | monitor 46–58 fps while moving (33 at the start of one run); app 8–9%, WindowServer 5.5–7% |
| Idle | **0% app**; WindowServer 3–4% | 0% | **1.0–1.4% app**; WindowServer 4–5% |
| Task toggle (CPU over 1 s) | 40 ms; 28 frames (the checkbox animates) | 10 ms; 2 frames | 20 ms |
| Fields on one screen, 1 / 20 / 200, CPU during a 3 s flick | Rune-drawn: 110 / 110 / 140 ms. Hosted: 120 / 100 / 250 ms | — | 100 / 110 / 160 ms |

Notes on the table:

- The first pass's Rune spring was not valid: the button was not pressed, so it shows 4 frames.
- The first pass's NSH scroll reading was taken after the list stopped; the second pass sampled
  during the flick.
- One-row change: covered by the task toggle; React's toggle touches one row and draws 2 frames.

## 6. Hosted fields in Rune, re-checked visibly

These were checked with [outside] and [seen]; the images are in `results/hosted/` and the log is
`log.txt`. The checks were geometry while scrolling, under a spring, a fade and a transform; a
popover and a blur passing over a field; resize; and focus moving between hosted and drawn fields
with real Tab presses.

| Check | Result |
| --- | --- |
| Spring width change | the AppKit field follows the spring (186 → 394 → 386 pt) |
| Fade | the field fades with its parent |
| Scale and rotation | the field shrinks **and is visibly rotated** |
| Popover passing over the field | the popover **covers** the field |
| Blur passing over the field | the glass **covers** the field |
| Scrolling | the field scrolls and is clipped with its container |
| Window resize (760x600 and 1300x900) | the field keeps its place |
| Tab between drawn and hosted fields | the order is correct both ways |
| Password field | the system "Passwords…" AutoFill popup appears under the hosted secure field |

Section 10.23 of spec 02 says the earlier run saw a cut-out and that rotation was ignored. This run
saw **neither**: both looked right. The only defect is outside: Rune's accessibility frame for the
placeholder lags one change behind (`probe-wide undone` reports the widened 388 pt).

## 7. Hot reload

The script is `dev/hmr_vm.py`. Each edit was saved, and the time to the change was measured by
polling the accessibility tree every 4 ms. Three runs of each edit. Results are in
`results/hmr/react.json` and `nsh.json`.

| Edit | React on Rune (dev mode) | Native Shell (`nsh dev`) |
| --- | --- | --- |
| Change a class or title | 76, 49, 101 ms; state (Count) kept; same process | rebuilt in 7–16 ms, "1 device"; **not visible in the window within 3 s** in any run. The source said "Counter R5h" while the window still showed "Counter". |
| Change a handler (+1 becomes +2) | 81, 80, 59 ms; the new handler ran (4 → 6); state kept | the old handler still ran (4 → 5) |
| Add a `useState` | 78, 78, 63 ms; **state reset** (Count went to 0); same process | not visible; state kept only because nothing reloaded |

The worker's own save-to-frame figure could not be read from React's log; the figures above
include the accessibility polling.

**Native Shell remount follow-up** (`dev/hmr_nsh_remount.py`, `results/hmr/nsh-remount.json`):
three runs of each edit, with a fresh `nsh dev` session.

- Edit the Basics card title: not visible after 3 s, and not visible after switching to Tasks and
  back.
- Edit a tab's accessibility label in the root `App.tsx`: same result.

In every run `nsh dev` printed "rebuilt App.tsx (5–7 ms), 1 device", so the build and the device
connection were there. The window still kept the code it was launched with.

So, in this setup, `nsh dev` on macOS did not update the running window at all. The cause was not
investigated. It could be a defect in Native Shell 0.9.0's macOS host, or a mismatch in how the
spike's demo is launched under `nsh dev`.

## Bugs found, with repro

Rune (and React, which shares the text engine):

1. **Japanese commit lost.**
   - Repro: Text tab, single-line field. Select Japanese Romaji, type `nihongo`, Space, Return.
   - Expected: 日本語. Actual: the field is empty. The candidate window does appear.
   - Evidence: `results/ime2/rune-*`.
2. **Return does nothing in the multi-line field.**
   - Repro: `rune-multi`. Command-A, type "line one", Return, type "line two".
   - Actual: "line oneline two". Down from the start then jumps to the end of the text.
3. **Command-Right with a selection** goes to the selection's end, not the line's end.
   - Repro: type "hello brave world", Command-Left, Option-Shift-Right, Command-C, Command-Right,
     Command-V.
   - Actual: "hellohello brave world". AppKit gives "hello brave worldhello".
4. **Option-Left with a selection** collapses to the selection start (14) instead of moving to
   the word start (12).
   - Repro: "hello brave world", then Shift-Left ×3, then Option-Left.
5. **Press-and-hold inserts the repeats.**
   - Repro: hold `e` for about 1 s, then pick é.
   - Actual: "eeee…é". AppKit gives "é".
6. **The context menu lacks the system items**: only Cut, Copy and Paste. No Look Up, Services or
   spelling.
7. **VoiceOver is stuck in Rune's own big list.**
   - Repro: 10,000 rows tab. VO-Right to the list, interact (VO-Shift-Down), then VO-Right
     repeatedly.
   - Actual: it stays on "Row 00000".
8. **The slider's role description is "circular slider"** [heard].
9. **Setting a slider's `AXValue` from outside** reports success and is ignored (stays 45).
10. **`AXValueChanged` is posted twice per keystroke.**
11. **Tab with Full Keyboard Access off.** On Controls nothing gets focus. On Tasks, focus never
    leaves "New task".
12. **Hosted controls are read as "(none)"** at their place in the order, and listed at the end of
    the tree.
13. **Hosted `NSTextField` and `NSTextView` have no undo**: Command-Z does nothing after typing
    or cutting.
14. **A hosted field's value set from outside** does not reach the shared Rune state.
15. **The hosted field's accessibility frame lags one change behind.**
16. **Japanese in the hosted `NSTextField` comes out garbled**: "g　おnおhいn".

React on Rune:

17. **A task's checkbox does not toggle with VoiceOver's activate** after interacting with the
    row.

Native Shell:

18. **No `AXValueChanged`** reaches an outside observer, for a checkbox press or for typing.
19. **The slider's `AXValue` is not settable** from outside. Increment works.
20. **Setting the Name field's `AXValue` from outside** changes the field, but the derived "Upper"
    text does not update.
21. **VoiceOver cannot reach unmounted rows**: it stops at Row 76 of 10,000.
22. **Tab labels are spoken lowercase** ("basics, tab") with no position.
23. **Tab moves through controls even with Full Keyboard Access off**, and draws no focus ring on
    the tab buttons.
24. **`nsh dev` edits do not appear in the running window**, not even after a remount or for an
    edit to the root `App.tsx`. Each rebuild is reported to "1 device".
    - Repro: `nsh dev` on the spike's `app/`. Edit the Counter card's title in `src/basics.tsx`,
      then switch tabs away and back. The title is unchanged.

## Settings changed and restored

These are from `results/settings/changes.log`; the baseline is in `results/settings/baseline.txt`.

| Time | Change | Restored |
| --- | --- | --- |
| 13:13–13:18, 13:25–13:48 | VoiceOver on (Fn-Cmd-F5), with its welcome panel answered "Use VoiceOver" | off; verified `voiceOver=false` at the end |
| 13:50–13:51 | Full Keyboard Access: `defaults write -g AppleKeyboardUIMode -int 2` | key deleted; it was unset before, and is unset at the end |
| 13:51–13:54 | Input sources: Pinyin – Simplified and Japanese Romaji enabled | disabled. Pinyin stayed enabled, so `AppleEnabledInputSources` was written back to the saved list (U.S. plus CharacterPaletteIM) |
| 14:15–14:17 | the same two input sources, for the second pass | disabled and the list written back; it matches the baseline at the end |
| during the editing tests | clipboard | saved before and restored after |
| 14:21 | removed an empty `~/.rustup` folder that our Rust set-up had created | — |
| 16:54 | removed `~/Library/Caches/vmt`, a system ML cache made when our tool tried text recognition | — |
| 17:30–17:32 | the two follow-ups: the demo source was edited for hot reload, and the clipboard was used for the editing test | the source was restored with `git checkout` (verified clean), and the clipboard was restored |

Nothing else was changed:

- No security setting.
- No privacy database entry.
- No login items.
- No sign-in.
- No other sessions touched.

## What could not be done, and why

- **Dictation**: there is no voice input.
- **Writing Tools**: not offered in any field, the AppKit reference included. The VM most likely
  lacks Apple Intelligence.
- **Pinyin in fields backed by AppKit text**: it did not engage, even in the AppKit reference. This
  is an automation limit, not a result.
- **Emoji insertion**: the picker opened, but search plus Return did not insert.
- **A real trackpad and real GPUs**: the scroll curves come from synthetic phased events, and the
  frame rates from a paravirtual GPU.

The two follow-ups that were left pending when the screen locked (the hosted `NSTextView` editing
keys and the Native Shell remount) ran at 17:30, after the screen was unlocked again.

## What is left in the VM

**Under `~/rouge-test`: 13 GB in total.**

| Folder | Size |
| --- | --- |
| `build/nsh` | 7.4 GB |
| `build/rune` | 4.6 GB |
| `tools` (Rust, Node, Bun) | 307 MB |
| `build/swift-cache` | 187 MB |
| `dl` | 94 MB |
| `repo` | 33 MB |
| `results` | 26 MB |
| the three checkouts | about 22 MB |
| `tmp`, `shots`, `logs` and `bin` | about 11 MB |

In the Rune checkout, the AppKit reference patch is applied; that is its one change.

**Outside `~/rouge-test`:**

- Nothing of ours is left.
- No Rune pipeline cache appeared in `~/Library/Caches`.
- macOS itself rewrote its own preference files while the input sources and VoiceOver were
  toggled (`com.apple.HIToolbox`, `com.apple.inputmethod.Kotoeri`,
  `com.apple.inputmethod.CoreChineseEngineFramework`, `com.apple.TextInputMenu`,
  `com.apple.universalaccess`, `com.apple.Accessibility`). It also created a container for the
  emoji picker (`~/Library/Containers/com.apple.CharacterPaletteIM`, 48 KB). These are system
  state and were left as they are.

No process of ours is running.
