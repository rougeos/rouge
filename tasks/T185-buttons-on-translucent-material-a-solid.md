---
id: T185
title: Buttons on translucent material: a solid white style, and a raised one (try)
status: done
owner: t185-material-buttons
area: kit
created: 2026-12-18
updated: 2026-12-22T19:13Z
preview: canvas kit/t185-dark-buttons: Buttons on a material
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
- 2026-12-22T15:37Z agent, iteration 2: The background changed: every button now sits on the material you settled today in T061, not the old frost.
  - That is white at 80% in light, #1e1e1e at 76% in dark, the 30 pt blur with stronger colors, and the window's content at #040404 in dark. Otherwise you would be judging the buttons on a background that is going away.
  - The candidates are as in iteration 1: A: macOS (white 25%, faint top edge, soft shadow), B: Lifted (opaque gray, no black ring), C: Quiet (white 17%, nothing else), and the Reference with the outline.
  - In light, the white raised buttons stand out a little less on the whiter material over the light part of the wallpaper; worth a glance too.
  - your turn: which dark version, or what to change
- 2026-12-22T15:42Z owner: Let's pull the actual window material choices I made with the other agent so that I can review the buttons on the actual material we'll use.
- 2026-12-22T15:42Z agent, state: working on it: putting the buttons on the window chrome you chose at 15:41 (the material made opaque until the compositor blurs)
- 2026-12-22T15:43Z agent, iteration 3: The buttons are now on the window chrome you chose at 15:41 in T061: the material made opaque, white in light and #181818 in dark, with the content at #040404.
  - A new switch at the top, Behind the window, opens on that; Blurred shows the material as it will be once the compositor blurs (T530).
  - Dark: A, B and C all read on #181818, none with the black ring; only the Reference row has it.
  - Light: one problem. On the opaque white chrome, the raised white buttons are white on white, shown only by their faint shadow (look at the rows in light).
  - Today's gray fills (first option of the button switch) still read on white; the raised white look only works over the blurred material.
  - your turn: which dark version; and for light on the opaque white chrome, keep today's gray fill until the blur, or something else?
- 2026-12-22T16:02Z owner: I like the A style for dark mode. The segmented control also needs to be updated.
  - In light mode however:
  - Without the blur this doesn't work. So we'll need to tweak the shade of the solid background until transparency lands.
  - Could the icons also get a little 3d effects through their border like you did in dark mode?
- 2026-12-22T16:02Z agent, state: working on it: A in dark, the segmented control to match, and a few light shades with the 3D edge
- 2026-12-22T16:05Z agent, iteration 4: Dark is A everywhere now, and the segmented control follows it: its track is drawn like an A button and the selected segment is a little brighter on it, with the same edge and no black ring.
  - Light, on the opaque white chrome: three solid shades for the buttons and the segmented track, each with the 3D edge (a white top edge and a short soft shadow under it). The selected segment stays white with that edge.
  - To look at: the rows compare Today's, A with white (iteration 3), and A with #f2f2f2, #ebebeb and #e3e3e3, each with a segmented control at the end. The switch under them sets the Files windows; it opens on #ebebeb.
  - your turn: which light shade, and is the 3D edge right (stronger, softer)?
- 2026-12-22T16:05Z agent: I read "the icons ... through their border" as the buttons' edges, as in dark. If you meant the glyphs inside the buttons, tell me and I'll try that instead.
- 2026-12-22T16:21Z owner: By changing the shade I meant changing the solid shade of the window background so that we can keep on using white buttons.
- 2026-12-22T16:21Z agent, state: working on it: white buttons, the window's opaque chrome in a few grays
- 2026-12-22T16:23Z agent, iteration 5: Understood: the buttons stay white, and the window's chrome gets a gray instead.
  - The rows now show A's white buttons (with the 3D edge) on the chrome as settled in T061 (white), then on #f5f5f5, #ededed and #e5e5e5, and today's buttons on #ededed to compare.
  - The switch at the top sets the Files windows' chrome the same way; it opens on #ededed. Dark is unchanged: A on #181818.
  - One thing to look at: on a gray chrome, a pressed white button (#e6e6e6) comes close to the chrome itself; its edge keeps it apart.
  - The chrome's shade was settled in T061, so I've passed this on to the coordinator; nothing outside this entry changes.
  - your turn: which gray for the chrome, and are the buttons and the segmented control right?
- 2026-12-22T16:23Z agent: A correction to iteration 5: the middle gray is now today's chrome, #ececec, labeled so (it was #ededed).
  - Whatever gray you pick is for now only: it is judged again when the compositor blurs behind windows (T530).
  - So the one question: which gray for the window chrome in light: #f5f5f5, #ececec (today's) or #e5e5e5?
- 2026-12-22T16:24Z owner: Let's go for e5e5e5
- 2026-12-22T16:24Z agent, iteration 6: #e5e5e5 it is: the entry now opens on it.
  - What is on screen is the whole design: A in dark, white buttons with the 3D edge in light, the segmented control to match, on a #e5e5e5 chrome until the compositor blurs (then judged again).
  - your turn: if anything is off, say so; otherwise this is what goes on to the checks.
- 2026-12-22T16:34Z owner: 3d edge in light is not visible at all. Look at it yourself and tweak
- 2026-12-22T16:34Z agent, state: working on it: the light edge
- 2026-12-22T16:35Z agent, iteration 7: You were right: the light edge could not show (a white top line on a white button). I looked at it close up at 2x.
  - Now every white button has a faint hairline all round, a little heavier along the bottom, and a soft lift under it; the selected segment has the same. Dark is unchanged.
  - your turn: is the edge right now (stronger, softer)?
- 2026-12-22T16:36Z owner: No, I prefered the previous version. Just forget about that specific 3d effect. The shadow is enough.
- 2026-12-22T16:37Z agent, iteration 8: Back to the previous light look, with the 3D edge gone: the white buttons and the selected segment have only their short shadow. Dark unchanged.
  - your turn: if anything else is off, say so; otherwise this is the design that goes on to the checks.
- 2026-12-22T16:37Z owner: Ok. Ship it.
- 2026-12-22T16:38Z agent: Thank you. Shipping goes through the coordinator: I've told them the design is settled, and the checks and the landing start on their word.

## Done when

- [x] A canvas entry showing the Files window with translucent chrome over a wallpaper, with a switch: today's buttons, solid white, solid white and raised;
  - light and dark (dark's fill proposed from the segmented control's selected segment in dark, and said); over a light and a dark part of the wallpaper
- [x] Every state of the new style shown: rest, pressed, toggled on, open, disabled, keyboard focus; for a text button, an icon button and joined buttons, at each control size; nothing changes on hover
- [ ] Nothing outside the entry changes; the toolbar's other controls (search field, segmented control, title) shown as they are beside the new buttons, with a note of which look out of step
- [x] The workflow run read by the coordinator; landed on main; looked at from the Mac's GPU renderer over the wallpaper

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
- 2026-12-22T15:37Z Committed 0ad53ae7 on kit/t185-dark-buttons, [skip ci]: at the coordinator's word, the entry is on the material the owner settled today (T061, D226) instead of the old frost.
  - White at 80% in light, #1e1e1e at 76% in dark, 30 pt blur, saturation 2.4; window content #040404 in dark. Values copied from kit/t061-frost.
  - The preview-only contentFill on WindowChrome is taken from kit/t061-frost's 01ad5fae unchanged (same base blobs), so the branches merge cleanly.
  - Checked: type check clean; off-screen render at scale 2 in light and dark, read: candidates still distinct in dark, no ring but on the reference; in light the white raised buttons stand out less on the whiter material over the light wallpaper part.
- 2026-12-22T15:37Z Plan, from the coordinator: when T061 lands on main, merge main into kit/t185-dark-buttons, drop the copied contentFill lines and the literal material values for main's tokens (window-content, the material token and its utility), resolving the two library files to main's side.
- 2026-12-22T15:43Z The owner in the thread, 2026-12-22T15:42Z: "Let's pull the actual window material choices I made with the other agent so that I can review the buttons on the actual material we'll use."
  - Committed f7e27acb on kit/t185-dark-buttons, [skip ci]: a Behind the window switch, opening on the chrome the owner chose in T061 at 15:41Z (the material made opaque until T530: white in light, #181818 in dark, content #040404 in dark), and Blurred (the material over the wallpaper).
  - Checked: type check clean; off-screen render at scale 2, light and dark, read.
  - Dark: all three candidates read on #181818; only the reference has the ring.
  - Light: on the opaque white chrome the raised white buttons are white on white, shown only by their faint shadow; put to the owner as a question.
- 2026-12-22T16:02Z The owner in the thread, 2026-12-22, answering iteration 3:
  - "I like the A style for dark mode. The segmented control also needs to be updated."
  - "In light mode however: Without the blur this doesn't work. So we'll need to tweak the shade of the solid background until transparency lands."
  - "Could the icons also get a little 3d effects through their border like you did in dark mode?"
  - Settled: dark is A (white at 25%, brighter when pressed, faint light top edge, soft short shadow). Open: the segmented control in A's style; light's solid shade on the opaque chrome, with a 3D edge.
- 2026-12-22T16:05Z Committed cf4bf683 on kit/t185-dark-buttons, [skip ci]: iteration 4.
  - Dark: A only (B and C removed). The segmented control follows A: track white 25% with A's edge, selected segment white 20% over it with the same edge, no ring.
  - Light on the opaque chrome: three opaque shades for buttons and the segmented track, #f2f2f2 / #ebebeb / #e3e3e3, pressed #e6e6e6 / #dedede / #d6d6d6, on one rung further; 3D edge: inset 0.5 pt white top at 90% and 0 0.5 1 black 25%, in place of shadow-xs; the selected segment stays white with that edge.
  - The trial's context now also reaches segmentedControl.tsx (default unchanged); the entry's own switches are outside it.
  - Checked: type check clean; off-screen render at scale 2, light and dark, read: dark rows identical and ringless but for today's; the three light shades stand out on the white chrome, the edge shows as a soft shadow under each.
- 2026-12-22T16:21Z The owner in the thread, 2026-12-22: "By changing the shade I meant changing the solid shade of the window background so that we can keep on using white buttons."
  - So: buttons stay white (A's light look) with the 3D edge; the opaque window chrome in light gets a gray. The chrome's shade was settled in T061 (white), so it goes to the coordinator; the round shows candidates in this entry only.
- 2026-12-22T16:23Z Committed 9201c791 on kit/t185-dark-buttons, [skip ci]: iteration 5.
  - Buttons: A. Light white, #e6e6e6 pressed/open/on, 3D edge (inset 0.5 pt white top at 90%, 0 0.5 1 black 25%) in place of shadow-xs. Dark as iteration 4.
  - Segmented: light keeps today's track, selected segment white with the 3D edge; dark as iteration 4.
  - Chrome in light (entry only): white (T061) beside #f5f5f5, #ededed, #e5e5e5; dark #181818; Blurred kept. The light button shades of iteration 4 are removed.
  - Checked: type check clean; off-screen render at scale 2, light and dark, read: white buttons stand out on all three grays; on #ededed a pressed button (#e6e6e6) is close to the chrome and is held apart by its edge.
- 2026-12-22T16:23Z Committed af63140b, [skip ci]: at the coordinator's word, the light chrome candidates are #f5f5f5, today's #ececec (labeled) and #e5e5e5, beside T061's white; the entry says the gray is interim until T530. The coordinator: the shade is decided in this round; the token itself is T061's, changed in T185's own landing after T061 is on main. Rendered off screen and read.
- 2026-12-22T16:24Z The owner in the thread, 2026-12-22: "Let's go for e5e5e5".
  - Settled so far, in the owner's words: "I like the A style for dark mode. The segmented control also needs to be updated."; "By changing the shade I meant changing the solid shade of the window background so that we can keep on using white buttons."; "Let's go for e5e5e5".
  - The design as it stands (entry Lab/Materials, "Buttons on a material: solid and raised (try)", branch kit/t185-dark-buttons at 4f2ecc01):
  - Light buttons: white; pressed, open and on #e6e6e6, on and pressed #d9d9d9; 3D edge inset 0 0.5 0 white 90%, 0 0.5 1 black 25%, in place of shadow-xs; primary ink.
  - Dark buttons (A): white 25%; pressed, open, on 35%; on and pressed 45%; edge inset 0 0.5 0 white 15%, 0 0.5 1 black 25%; no ring.
  - Joined: the same shape and edge; members' presses fill-3 (light) and fill-2 (dark) over it.
  - Segmented: light today's track (fill-2), selected white with the 3D edge; dark track white 25% with A's edge, selected white 20% over it with the same edge, no ring.
  - Window chrome until T530: light #e5e5e5 opaque (interim), dark #181818; content #ffffff / #040404.
  - Waiting for the coordinator's word before any verification.
- 2026-12-22T16:34Z The owner in the thread, 2026-12-22: "3d edge in light is not visible at all. Look at it yourself and tweak"
- 2026-12-22T16:35Z Committed 2491bdc6, [skip ci]: the light 3D edge, which I measured as invisible at scale 2 (a white top edge cannot show on a white button; only a faint shadow did).
  - Now: 0 0 0 0.5 black 12% (a hairline all round), 0 0.5 0.5 black 20% (heavier at the bottom), 0 1 2 black 8% (a soft lift); on buttons, joined buttons and the selected segment. Dark unchanged.
  - Checked: type check clean; off-screen render at scale 2 read, light: the edge shows as a crisp hairline darker at the bottom on #e5e5e5.
- 2026-12-22T16:37Z The owner in the thread, 2026-12-22: "No, I prefered the previous version. Just forget about that specific 3d effect. The shadow is enough."
  - Settled: in light, the white buttons keep only the previous shadow (0 0.5 1 black 25%); no hairline, no top edge.
- 2026-12-22T16:37Z Committed 38dabf7a, [skip ci]: light back to the shadow alone (0 0.5 1 black 25%), no hairline and no top edge; rendered at scale 2 and read: as iteration 6.
- 2026-12-22T16:38Z The owner declared the design right, in the thread, 2026-12-22: "Ok. Ship it."
  - The owner's settled remarks, in their words: "I kind of like the solid raised version for light mode" (12:50Z); "I like the A style for dark mode. The segmented control also needs to be updated."; "By changing the shade I meant changing the solid shade of the window background so that we can keep on using white buttons."; "Let's go for e5e5e5"; "I prefered the previous version. Just forget about that specific 3d effect. The shadow is enough."; "Ok. Ship it."
  - The entry: Lab/Materials, "Buttons on a material: solid and raised (try)"; branch kit/t185-dark-buttons at 38dabf7a.
  - Values for the checks:
  - Light buttons (text, icon, bare icon, joined): white; pressed, open and on #e6e6e6; on and pressed #d9d9d9; shadow 0 0.5 1 black 25% in place of shadow-xs; primary ink.
  - Dark buttons (A): white 25%; pressed, open and on 35%; on and pressed 45%; inset 0 0.5 0 white 15% and 0 0.5 1 black 25%; no ring.
  - Joined: the shape in the same fill and shadow; members' presses fill-3 (light), fill-2 (dark) over it; separators line-2.
  - Segmented: light today's fill-2 track, selected white with 0 0.5 1 black 25%; dark track white 25% with A's edge, selected white 20% over it with the same edge, no ring.
  - Window chrome until T530 (interim): light #e5e5e5 opaque, dark #181818; content #ffffff / #040404. The chrome token is T061's: changed in T185's landing after T061 is on main.
  - Nothing on hover; disabled fades the whole control; focus ring from the keyboard only.
  - Not done: verification (checks, workflow run) waits for the coordinator's word.
- 2026-12-22T16:38Z The owner declared the design right in the thread at 16:37Z: 'Ok. Ship it.' (read by the coordinator in the task file), after 'No, I prefered the previous version. Just forget about that specific 3d effect. The shadow is enough.' The coordinator's ruling on scope: it ships as the default for controls on a window's material (toolbar, header, sidebar) in every app, set by a context from the window's chrome and read by the button, the joined group, the icon button and the segmented control; nothing changes on content or opaque surfaces; what the entry does not show (the search field and text fields on the material, a select's trigger, states not drawn) stays as today and is listed for the owner as follow-ups. Verification starts on the parts that do not need T061; the merge and the #e5e5e5 chrome token wait for T061 on main.
- 2026-12-22T16:39Z The coordinator's word, 16:38Z: it ships as the default on any window's material (a library context set by the window's chrome, read by Button, JoinedButtons, IconButton, SegmentedControl; nothing changes on content or opaque surfaces); start now on the library change, the checks, the entry kept as reference without its switch, and changes.md; the chrome gray after T061 is on main; every push [skip ci], one batched remote job, the workflow run on the coordinator's word.
- 2026-12-22T16:50Z Library change written (not yet committed):
  - material-context.ts: OnMaterial, set by the window frame on the unified layout's bar and body; the content card, popovers and dialogs set it back. No export, no prop.
  - Button (light, not bare), IconButton (base, filled or bare), JoinedButtons and SegmentedControl read it; button-surface.ts and the trial's variants are gone.
  - Tokens: material-control, -pressed, -on-pressed, material-segment, shadow-material-control (theme.css, tokens.md).
  - The entry keeps its rows on and off the material, without the switch; test/material-buttons.mjs measures them, and runs each check on the off row (today's look), which must fail it.
  - changes.md has its Note. Type-check clean; an off-screen render is running.
- 2026-12-22T17:05Z Commit a56e3f07: the material look is the default on a window's chrome; merged origin/main (e478370a, changes.md conflict resolved, both entries kept); pushed [skip ci].
  - Remote run 20261222-165136-59a4 at e478370a passed (43 s): the components' unit tests (61 pass), the entry's snapshot, test/material-buttons.mjs (63 checks on the material row, light and dark, 55 of them also seen to fail on the off row in today's look), checks.mjs on the entry, toolbar-size.mjs (12).
  - Not blind-tested, as today's look passes them too: the buttons' dark ring (today's buttons have none; the segment's ring is blind-tested) and a press brightening in dark.
  - Off-screen render on the Mac read: the rows and the Files toolbars show the settled look; the off row is today's.
  - Waiting: T061 on main for the chrome token (#e5e5e5), then the picture count; the workflow run on the coordinator's word.
- 2026-12-22T17:06Z Step 1 is done on kit/t185-dark-buttons (e478370a): a context set by the window's frame and reset by the card, a popover and a dialog; Button, IconButton, the joined group and the segmented control read it; tokens for the fills and the shadow replace the trial's literal grays. Remote job 165136-59a4: 61 unit tests, the new check 118 PASS (55 of its checks seen to fail on today's look; two cannot, as today's look passes them too). What the entry did not show keeps today's look and is T550. Step 2 (merge with the material, the light chrome's #e5e5e5, pictures counted) waits for T061 on main.
- 2026-12-22T17:06Z The coordinator, 17:06Z: step 1 is as ruled; the seven unshown items are T550, a round of their own. For step 2: rename the entry without '(try)' and move the preview with it, and measure the light selected segment. The measure is in (the short shadow under the segment, 8 levels at least, blind-tested), to run with step 2. Step 2 waits for T061 on main.
- 2026-12-22T18:00Z preview: canvas kit/t185-dark-buttons: Buttons on a material
- 2026-12-22T18:00Z Step 2 started on the coordinator's word (T061 on main, bacd3199).
  - Merged origin/main (ee868a96): main's side of window-context.ts and windowContent.tsx (contentFill gone), the card still sets the material context back; the entry uses main's MATERIAL.
  - The light chrome token is #e5e5e5 (theme.css, tokens.md), the owner's words cited.
  - The entry is renamed 'Buttons on a material'; the preview set to it; the check follows.
  - Remote job 20261222-180050-d94a: the checks, and every picture before (main) and after, to count what changes.
- 2026-12-22T18:16Z Remote job 20261222-180050-d94a at ee868a96 (290 s): every picture of the pictures job's folders, plus apps/files, before (main) and after.
  - 181 of 758 differ: components 8+8, code examples 2+2, apps/files 2, prototypes 79 (2 of them the renamed entry, new), Tasks 40+40.
  - Light: every unified window's chrome (255 to 229, max 26 where only the chrome changed); light and dark: the buttons on it (max 43 to 67).
  - Two checks failed, both fixed in b40d8806: the light segment's blind test (shadow-xs darkens the track 9 levels, the new shadow 38: threshold 8 raised to 20), and window-layout's light inset (the card's line-1 hairline over white is #e5e5e5, the chrome's tone, so the card shows a device pixel further in; the check now allows that one pixel when the hairline is the chrome's tone). The inset fix was tried on a local render of both window layout entries.
  - Everything else passed: unit tests 61, material-buttons 119 PASS, checks.mjs on the prototypes and the components, toolbar-size.
- 2026-12-22T18:18Z The coordinator read the sample (18:17Z) and gave its word for the workflow run. Merged origin/main (3d16cefd) and pushed 7fe07d02 with [x86_64-now]; cargo's lock untouched. Owed before landing: the app-grid launcher's picture explained, ci pictures against main compared with the 181, each job's conclusion and the two checks' lines on both architectures.
- 2026-12-22T18:44Z Step 2 is on main as 3365bb2c, from run 51134071792 at 7fe07d02, read by the coordinator: every job that ran passed on both architectures; unit and pictures 837 PASS and 18 KNOWN on each; the material-buttons and window-layout lines pass, the two edited checks included; no FAIL. One line is unjudged on x86_64 (the canvas switching, on a runner 1.5 times slower than its reference), which passed on arm64.
  - Pictures against main: 186 of 808 differ, each an entry with a light window chrome or buttons on the material. The launchers' faint difference (at most 3 levels in dark, 6 in light, over the whole panel) is the panel's blur of the windows behind it.
- 2026-12-22T18:56Z Landed on main by the coordinator as 3365bb2c (run 51134071792, both architectures).
  - My read of the run matched: material-buttons 120 lines and window-layout 38 on each architecture, no FAIL; 186 of 808 pictures differ against main's run (the same set as the remote count, plus window-edge's 9 light pictures it did not render, less apps/files' 2 the workflow does not draw).
  - The app-grid launcher: every differing pixel lies inside the desktop's screen box, behind the full-screen launcher's material (none on the tiles or the switches), so the blurred windows' chrome and buttons seen through it.
  - Cleaned: build/t185 in my worktree (410 MB) and /src/build/t185 in remote slot 1 (364 MB). Left: /src/build/t185 in remote slot 2 from the first remote job (two entries' snapshots, a few MB), which the machine removes after 3 days.
- 2026-12-22T19:13Z checked: A canvas entry showing the Files window with translucent chrome over a wallpaper, with a switch: today's buttons, solid white, solid white and raised;
- 2026-12-22T19:13Z checked: Every state of the new style shown: rest, pressed, toggled on, open, disabled, keyboard focus; for a text button, an icon button and joined buttons, at each control size; nothing changes on hover
- 2026-12-22T19:13Z checked: The workflow run read by the coordinator; landed on main; looked at from the Mac's GPU renderer over the wallpaper
- 2026-12-22T19:13Z done

## Result

Buttons on a window's material have the look the owner chose, as the library's default.

In light they are white with a short shadow and no edge, on a window chrome of #e5e5e5 (the owner: "Let's go for e5e5e5", then "The shadow is enough." and "Ok. Ship it."). In dark they are the raised style A. The segmented control follows in both. Off the material (the content, a popover, a dialog) nothing changed.

On main as 3365bb2c, from run 51134071792, read by the coordinator: every job passed, 120 lines of the new check on each architecture; 186 of 808 pictures changed, each one an entry with light chrome or buttons on a material.

Looked at by the coordinator on the Mac's renderer from main after the rebuild of the owner's canvas, light and dark, every state and both Files windows over the wallpaper.

The third item (nothing outside the entry changes) was the first step's rule and ended when the owner asked for the look to ship as the default.

The gray chrome is for now: it is judged again when the compositor blurs behind windows (T530). The light content card's hairline on the gray chrome is noted for T550.
