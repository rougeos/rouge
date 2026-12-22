---
id: T185
title: Buttons on translucent material: a solid white style, and a raised one (try)
status: in-progress
owner: t185-material-buttons
area: kit
created: 2026-12-18
updated: 2026-12-22T15:35Z
waiting: the owner
preview: canvas kit/t185-dark-buttons: Buttons on a material: solid and raised (try)
---

## Goal

The owner, 2026-12-18: "Let's do a test of a new style of button just for when used on transclucent material that has a solid white background. Maybe even raised a little (like the segmented selected state), and have a canvas show it with the files app."

Today a button on a window's translucent chrome is drawn with the same translucent gray fill as on an opaque surface (and a bare icon button with none), so over a wallpaper it takes the wallpaper's tone.

To try: a button style for translucent material with a solid white fill, and a second with the small raise the segmented control's selected segment has.

## Choice

Buttons on a translucent material, the trial you asked for.

To see: Lab / Materials / "Buttons on a material: solid and raised (try)": the Files window over a light and a dark part of a wallpaper.

The switch shows today's buttons, a solid fill, and the same fill raised with the selected segment's shadow. Nothing outside this entry has changed.

1. Solid and raised, on every translucent material
2. Solid, not raised
3. Keep today's
4. Something else (say what)

Lean: 1

## Answer

- 2026-12-22T12:50Z wrote: I kind of like the solid raised version for light mode, but the black version looks bad with the strong black outline around it. We need to go back to the drawing board for the dark mode version before I approve any change. Can you check how macOS did it before liquid glass?

## Thread

- 2026-12-22T12:59Z agent, iteration 1: Three new dark versions, light unchanged: all three keep the raised white you liked in light.
  - What macOS did before glass: in dark, a toolbar button's surface is a translucent white (AppKit's control color is white at about 25% in dark), so the wallpaper's tint shows through.
  - A press brightens it instead of darkening it. There is no dark ring round a control: the dark outline and light rim are the window's.
  - From Big Sur to Sequoia the bezel is hidden at rest and shown under the pointer; Mojave and Catalina kept it at rest. Sources are in the entry's first note.
  - The black outline was the shadow you saw on the segmented control's selected segment: a 0.5 pt black ring at 60% (shadow-xs in dark).
  - To look at: Open Preview, switch the canvas to dark. Each row shows every state over the light and the dark part of the wallpaper; the switch drives the Files windows.
  - A: macOS: white at 25%, brighter when pressed, a faint light top edge and a soft shadow.
  - B: Lifted: today's opaque gray and lift, with no black ring; a light top edge instead.
  - C: Quiet: white at 17%, brighter when pressed; no edge, no shadow.
  - Reference: today's raised dark, the one with the outline, kept for comparison.
  - your turn: which dark version, or what to change

## Done when

- [ ] A canvas entry showing the Files window with translucent chrome over a wallpaper, with a switch: today's buttons, solid white, solid white and raised;
  - light and dark (dark's fill proposed from the segmented control's selected segment in dark, and said); over a light and a dark part of the wallpaper
- [ ] Every state of the new style shown: rest, pressed, toggled on, open, disabled, keyboard focus; for a text button, an icon button and joined buttons, at each control size; nothing changes on hover
- [ ] Nothing outside the entry changes; the toolbar's other controls (search field, segmented control, title) shown as they are beside the new buttons, with a note of which look out of step
- [ ] The workflow run read by the coordinator; landed on main; looked at from the Mac's GPU renderer over the wallpaper

## Log

- 2026-12-18T09:35Z started
- 2026-12-18T09:38Z Started on kit/t185, branched from kit/t180 (both change Button.tsx; T180's ink context sits beside this one).
  - ButtonSurfaceContext in Button.tsx ('today' default, 'solid', 'raised'), exported for the entry;
  - the entry 'Buttons on a material: solid and raised (try)' in apps/prototypes/materials/buttonsOnMaterial.canvas.tsx: Files with its chrome in material A over a light and a dark part of a wallpaper, and a strip of every size and state.
  - Fills: light white, pressed/open #e6e6e6 (fill-3 over white), on the same; dark #565656 (fill-4 over the window tone), pressed #676767 (fill-5). Raised: shadow-xs, the selected segment's.
- 2026-12-18T09:50Z Done on kit/t185 at e970af9a (branched from kit/t180).
  - Dark fill changed to #6a6a6a (the selected segment's fill-4 over its track's fill-2 over the window tone, made opaque): #565656 was 1.06:1 against the dark material over a light wallpaper.
  - Solid buttons take the primary ink: secondary on the dark fill is 2.97:1.
  - Fill against material, today's vs solid: light appearance 1.18 -> 1.46 (light wallpaper), 1.16 -> 1.81 (dark wallpaper); dark appearance 1.21 -> 1.44, 1.40 -> 2.33.
  - Remote checks: typecheck clean, structure test 4/4, entry snapshots in all three states. Workflow run started by hand (the WIP pushes were [skip ci]): 50270068346.
- 2026-12-18T10:06Z Run 50270068346 passed on e970af9a (arm64). Ready for the coordinator.
- 2026-12-18T10:07Z Landed on main as 125e359a (run 50270068346 read: arm64 green; two hunks in the button file resolved by the coordinator to the branch's side, which is main's lines plus the surface condition; the entry's group set to Lab/Materials, where the cleanup put the other materials entries).
  - The raised side's picture in light read: the solid buttons stand clearly on the material over both wallpaper parts. The entry is a new file: it appears in the owner's canvas at the next restart.
- 2026-12-18T10:36Z T180's choice landed: an icon button is the primary ink at rest everywhere, so the try's own ink rule for icon buttons is gone from Button.tsx (the text button's label rule stays).
- 2026-12-22T00:23Z asked: Buttons on a translucent material, the trial you asked for. To see: Lab / Materials / "Buttons on a material: solid and raised (try)": the Files window over a light and a dark part of a wallpaper. The switch shows today's buttons, a solid fill, and the same fill raised with the selected segment's shadow. Nothing outside this entry has changed. (1: Solid and raised, on every translucent material; 2: Solid, not raised; 3: Keep today's; 4: Something else (say what))
- 2026-12-22T12:50Z answered: I kind of like the solid raised version for light mode, but the black version looks bad with the strong black outline around it. We need to go back to the drawing board for the dark mode version before I approve any change. Can you check how macOS did it before liquid glass?
- 2026-12-22T12:51Z The owner answered, 2026-12-22T12:50Z: "I kind of like the solid raised version for light mode, but the black version looks bad with the strong black outline around it. We need to go back to the drawing board for the dark mode version before I approve any change. Can you check how macOS did it before liquid glass?"
  - Decided by the coordinator on that: nothing of the trial becomes a default. A new agent takes the task as a design round: first how macOS drew a toolbar button in dark before its glass redesign, from public sources only; then three or four dark versions in the same entry, with today's kept as the reference; the owner answers in the thread.
- 2026-12-22T12:52Z assigned: t185-material-buttons
- 2026-12-22T12:52Z started
- 2026-12-22T12:59Z Research: how macOS drew toolbar buttons before its glass redesign (public sources only).
  - Big Sur to Sequoia (11 to 15): no bezel at rest; it comes back under the pointer; a control with text keeps a stroke border; no material behind the toolbar's items (documented: Apple, WWDC 2020, Adopt the new look of macOS).
  - Each state is a different degree of semi-transparent gray fill, no border (observed on macOS 11, in a browser engine's public bug report).
  - Mojave and Catalina (10.14, 10.15) drew a bezel at rest. In dark, controls are slightly translucent so the desktop's tint shows through, and a press brightens instead of darkening, for all controls (documented: Apple, WWDC 2018, Introducing Dark Mode).
  - The dark outline and light rim Apple describes in dark are the window's, not a control's (same session).
  - AppKit's color for the flat surface of a control: opaque white in light, white at 24.7% in dark (measured by a third party: a public dump of the system colors, macOS 12).
  - Our reading, not measured: a faint lighter top edge and a soft short shadow under a 10.14/10.15 bezel.
  - So: light, an opaque white surface (as the liked raised look); dark, a translucent white one, never an opaque gray, and no dark ring.
- 2026-12-22T12:59Z Where the strong black outline came from: shadow-xs in dark.
  - It is a 0.5 pt ring of black at 60% just outside the edge, plus a 0 1 2 shadow of black at 30% (theme.css, T142, modeled on macOS's window outline).
  - The trial copied the segmented control's selected segment, which has the same ring in dark today.
- 2026-12-22T12:59Z Committed f5a173b3 on kit/t185-dark-buttons (from main at a1456f88), [skip ci]: three dark candidates in the entry, light unchanged (raised) in all three.
  - A: macOS, white 25% at rest, 35% pressed/open/on, 45% on and pressed; inset top edge 0.5 pt white 15%, shadow 0 0.5 1 black 25%.
  - B: Lifted, the reference's opaque #6a6a6a/#7b7b7b with shadow 0 1 2 black 30% and an inset top edge 0.5 pt white 20%, no ring.
  - C: Quiet, fill-3 at rest, fill-5 pressed/open/on, white 40% on and pressed; no edge, no shadow.
  - Reference: today's raised dark, kept and labeled.
  - Every state side by side at the regular size over both wallpaper parts; the switch (default A) drives the Files windows and the strip of every size.
  - The surface context's new values are read only in this entry; its default stays today's.
  - Checked: type check clean; off-screen render at scale 2 in light and dark, read: the ring shows only on the reference row; light rows identical across candidates.
- 2026-12-22T12:59Z preview: canvas kit/t185-dark-buttons: Buttons on a material: solid and raised (try)
- 2026-12-22T12:59Z Iteration 1 posted in the thread (preview: kit/t185-dark-buttons, the entry Buttons on a material: solid and raised (try)). Waiting on the owner's choice.
- 2026-12-22T15:35Z Still waiting on the owner's answer to iteration 1 (posted 12:59Z); the task is in the owner's inbox, listeners running.
