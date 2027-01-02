---
id: D62
title: "The design language: first choices"
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D98, D232, D249, D250, D251, D254, D274, D287, D492]
specs:
  - specs/13-app-framework.md
---

# D62: The design language: first choices

The first choices for the look of the component library and the desktop: Inter and Fira Code; a warm yellow accent that users can change; no visual change on hover; short fades for popups; our own window frame with accent-coloured controls; continuous-curvature corners; and a new icon set in place of Lucide.

**Status:** decided on 2026-12-15 by the owner. Several items are marked "for now" by the owner and are to be judged in the canvas (D61).

## Context

The design language was written down from a reference app (D60, `kit/design/`). That work left questions the reference could not answer for a native platform: it uses Apple's system fonts, which cannot be shipped on our OS; it sits in a macOS window frame; its controls change text and icon colour on hover, which the renderer cannot do cheaply; and it uses the Lucide icon set with a number of icons redrawn.

## Options considered and what was chosen

- **Fonts.** Inter, Geist, IBM Plex or Noto for the interface; several monospace candidates. Chosen: **Inter**, and **Fira Code with its ligatures off**, "for now".
- **Accent.** Keep the reference's warm yellow or choose another; fixed or user-changeable. Chosen: **keep the warm yellow for now, and make the accent configurable.**
- **Primary buttons.** The reference's primary text button is monochrome and only its primary icon button is accented. Chosen: **keep that split for now.**
- **Motion.** Popups instant as in the reference, or animated. Chosen: **try a short fade for menus and tooltips, and add a little more motion to dialogs.**
- **Select.** Open below the trigger, or over it at the selected item as macOS does. Chosen: **below for now, and build the macOS way as well, so both can be tried side by side in the canvas.**
- **Window frame.** Design ours now or with the shell. Chosen: **design our own now, inspired by the macOS frame, with the window controls at the top left in the accent colour, each a step lower in brightness so the three can be told apart.**
- **Corners.** The reference uses curvature-continuous corners in many places. Chosen: **we must support them.**
- **Hover.** Change text and icon colour on hover as the reference does (asking for a renderer change, or re-running the view), or not. Chosen: **start with no change on hover, as macOS controls do, and see whether that is annoying.**
- **Icons.** Keep Lucide or change. Chosen: **change; the set is to be picked by the owner from a comparison of candidates.**

## Why

The owner's words, by item. Fonts: "Yes for Inter. For mono let's do Fira Code with no ligatures for now." Accent: "Keep the warm yellow accent for now. But we'll make it configurable." Motion: "Let's try a short fade, and for dialogs we'll work on adding a little more motion too." Select: "Let's keep under for now, but let's try the macOS way as well so that I can try both side by side on canvas." Window frame: "Yes, let's design our own. Inspired by the macOS one, but with accent color controls at the top left, that decrease in brightness to have a difference between the 3. Careful that the reference uses curvature continuity for a lot of corners, we will need to support that." Hover: "MacOS doesn't hover states for any of their controls, so I'm tempted to follow suit. [...] Let's start with no change on hover maybe, and we'll see if it's annoying." Icons: "We will also need to find a different icon set, I don't like that lucide doesn't have any filled icons, and their inter-icon alignment is poor (which is why we ended up overriding a lot of them)."

## Costs and accepted consequences

- Continuous corners are a renderer feature; whether Rune has them was not known when this was decided. If it does not, it is a patch on our fork (D67).
- No hover change removes the costliest gap between the reference look and the renderer, and departs from the reference. Rows in menus and lists still show which item the pointer is on; that is selection tracking, not a hover style.
- A select with two placements and a configurable accent are extra work in the first components.
- The window frame is designed before the shell exists, so it is judged in the canvas first.
- The icon set was chosen the same day: D68.

## Refinement, 2026-12-15: no entrance animation by default

After using the first motion in the canvas, the owner narrowed the motion choice above: "In general, I don't want entrance animations unless really needed. I prefer frame perfect UI as the baseline." It followed their remark on a list whose rows slid up when its page opened and when a filter changed: "The opacity animation is okay, but it also moves vertically for no reason."

- **What changes.** Nothing plays an entrance animation unless that motion has been judged to be needed. A screen, a list's rows, a popup: each appears complete in the frame in which it appears. The short fade for menus and tooltips and the extra motion for dialogs, chosen above to be tried, are no longer defaults: they may come back later for dropdowns, dialogs and tooltips, case by case ("We might add entrance/exit animations to dropdowns/dialogs/tooltips later. But once we already have a rock solid foundation").
- **The order of work.** "Animations are added once we have consistent, high performance, frame perfect UI." Until the components and the canvas are exact in every frame and fast, no animation is added to them, the candidates above included; the work goes into correctness and performance first.
- **What stays.** Motion that explains a change the user caused or must notice: a switch's thumb, a layout animation that moves only what moved, a spring that follows a finger.
- **In the framework.** Entrance and exit motion stay available to app developers as styling choices; the rule is about our own components and apps, and about defaults: the framework never adds entrance motion an element did not ask for.
- **Cost accepted.** Less visual softness than current desktop systems, in exchange for an interface that is exact in every frame; it fits the consistency rule for the framework (D70).

## Refinement, 2026-12-15: buttons at rest, and what still moves

Answers by the owner to questions the first components and their review raised.

- **Icon buttons carry a standard button's background at rest.** With no hover change, a bare icon does not show that it can be pressed: "IconButtons for toolbars and such should probably have the same background as standard buttons if they have no hover. Like pre-liquid glass macOS. So we can try that. But depending on what it looks like when we start building apps, I might decide that we need both styles." Both styles are kept: the filled one is the default, the bare one stays as a variant.
- **Borderless text buttons follow the same rule,** and both variants are kept until apps show which is needed.
- **The window controls show their glyphs while the pointer is over them.** This is the one change on hover, as on macOS.
- **The switch's thumb keeps its travel animation** ("the implementation is good"). It is the exception to "state changes are not animated"; other controls may get motion later.
- **Still to be chosen by the owner, in the canvas, side by side:** the control scale (three candidates), the colour of marks on the accent (white, or a dark ink chosen for contrast), and the small size's text (12 px or 13 px).

## Supersedes and superseded by

Answers Q80 except for the icon set. Builds on D49 and D60. The user-experience reference is D63.

## Where the detail lives

- [kit/design/](../kit/design/README.md)
- [specs/13-app-framework.md](../specs/13-app-framework.md), section 8

## Refinement, 2026-12-15: one control scale, and state changes are not animated

Decided by the owner, after using the first components in the canvas.

- **One control scale.** "Let's also make sure that the control scale is more consistent than in [the reference app]. Let's have the same sizes for iconbutton, button, text inpout, select, etc." Every control that sits in a row with others offers the same named sizes, and at a given size they share height, corner radius, text size, icon size and padding rule, defined once. The first components had inherited the reference app's per-component sizes: four for a button, five for an icon button, three for a text input, with heights that did not all match.
- **A press is not animated.** "Right now the pressed state is animated. Let's have it not be animated for now." The renderer's default animated every pressed style (a short spring down, a longer one on release). The framework now sets pressed and hover styles to change at once, both ways, for every element.
- **One focus treatment.** The owner pointed out that a text input's focus looked nothing like the ring on the other controls. Every focusable component uses one focus ring, defined once.

What is still open: the scale itself (how many sizes and which heights), which the owner settles from a canvas entry that lines every control up at each size.

Cost accepted: components that looked right at the reference app's own sizes change size, and the size names a developer writes change before anything is released.

## Refinement, 2026-12-16: the control scale is 20 / 24 / 28

The owner chose the scale after seeing three candidates side by side in the canvas (22 / 26 / 32, nearest the reference app; 20 / 24 / 28, the heights measured on current macOS; 16 / 20 / 28, classic macOS): "For the sizes: let's do the macOS sizes of 20/24/28, with the 20 controls at font 12px."

- Small, regular and large controls are 20, 24 and 28 pt high. Text is 12 pt at small; regular and large keep the candidate's 13 and 14 pt.
- The same message asked for a correction: "the checkboxes and radio controls look too big at regular and large, so we need to fix that." Their boxes (16 and 18 pt in the candidate as drawn) are to be reduced, measured against the platform's own checkbox and radio at each control size.
- The reason given is the choice of the macOS sizes; no further reason was given. It fits D63 (behaviour follows the classic macOS guidelines) and D74 (our own look, on every platform).
- The choice is provisional. The owner, the same day: "I'm still 40% on the fence, so I might come back on this size decision." So the other two candidates stay in the code and in a comparison entry of the canvas, and changing the scale stays a one-line change.

## Refinement, 2026-12-16: the sidebar, the toolbar and the window after the first prototype

After using the Files prototype in the canvas, the owner asked for three changes, the last two as trials:

- **Sidebar rows start with their icon,** aligned with the section titles, with no column kept for a disclosure arrow. The arrow is a button that shows while the pointer is over the row ("We can have the collapse chevron button on hover, like in [the reference app]"). This is an exception to "nothing changes on hover", limited to controls a row reveals; the button also shows while the row has keyboard focus, so it does not depend on a pointer.
- **Toolbar controls one size up,** 28 pt, "so that they're the same size as the sidebar rows". A trial: the regular size stays in a compare entry.
- **A unified window:** "The toolbar doesn't have a separator, the top background and sidebar background are just one background. The content section is rounded, and has a padding in all directions (small right/bottom)." A trial: the divided layout stays as a choice of the window component and in a compare entry.

No reason was given beyond the wish to try them and the likeness to the reference app. The rounded content area is what makes scroll bar insets necessary (spec 13).
- **Focus rings come from the keyboard only:** "focus rings should never appear on click (except for text inputs), they should only appear through keyboard selection", and "don't have a focus ring on the whole sidebar, only on a row". Given as rules, not trials, on the same day.
- **The switch shows a press on its thumb only;** the track's colour is off or on and does not change while pressed. The owner asked for it the same day, after a press colour on the track was found to cut into the track's fade; a macOS switch measured in the test VM does the same.
- **Nothing fades in when a window's content appears.** The owner saw the Files and Messages prototypes' content fade in and repeated the rule ("I said I didn't want these kind of animations for now"). It was a defect, not a choice: the first frame that shows a screen must be its settled picture, and a check on drawn frames is being added for every canvas entry.
- **Larger window corners,** "to match macOS 27. With curvature continuity of course." The radius is to be measured on macOS 27 in the test VM and set as one token; what sits in a window's corner (the window buttons, the content card of the unified layout, a scroll bar's inset) follows from it.
- **Motion is opt-in in the framework itself:** "Can we disable the 'default fade' behavior across the board? It should be opt-in, not opt-out." The renderer's defaults (a fade on appearing, a spring on moving) are turned off at the root; an element moves only when its style asks (spec 13).

## Refinement, 2026-12-16: a menu row is 28 pt

Shown rows of 28 pt (as the large controls and the sidebar's rows; the default until then) beside rows of 24 pt in the canvas, the owner chose 28 pt, in the task board's app (T021). No reason was given beyond the choice.

## Refinement, 2026-12-16: the control scale of 20 / 24 / 28 is kept

The scale was chosen earlier the same day as provisional ("I'm still 40% on the fence"). Asked again in the task board's app with the three candidates side by side in the canvas (T035), the owner kept 20 / 24 / 28. It is no longer provisional. The comparison entry and the two other candidates can be removed from the code when the components are next touched.

## Refinement, 2026-12-16: lists do not animate for now; when they do, by React key

The owner found the animations of lists buggy and gave two acceptable outcomes: "Either we do no animations at all for now, or we need to properly fade in/out the new/old items, and properly move the items, even when scroll moves at the same time." Following the earlier rule that animation comes after a consistent, frame-perfect interface, the orchestrator took the first for now: an added, removed or moved item is at its final place in the first frame that shows the change (T044).

The second is the bar for list animation when it is built (T045, opt-in), with the owner's rule for identity: "we should respect react keys to know when to keep or not. If the parent list is a different key/gets remounted, there should be no animations at all." The same key is the same item (kept, and moved if its place changed); a new key is a new item; a list that is mounted, remounted or given a different key shows its items at once, with no animation.

## Refinement, 2026-12-16: a sidebar row is 28 pt

Asked in the task board's app with the three heights side by side in the canvas (T026), the owner chose 28 pt: the same height as the large controls, the menu rows and the toolbar's controls now being tried. It was already the default; it is no longer provisional.

## Refinement, 2026-12-16: our message bubbles are a tint of the accent

Asked to choose between the full accent with white text and a monochrome bubble (T022), the owner chose neither: "Check what is done in [the reference app]. We use a variant of the accent. But also, we might change the accent per app, like Apple does, so that they have more personality."

What the reference app does, read from its source: the sender's own message sits on the accent at 30% strength in the light appearance and 60% in the dark one, with the ordinary primary text color on it, not white. Ours follow that (T046). It also removes the contrast problem that the full accent with white text had (about 1.9:1 on the light accent).

The second sentence is not a decision: an accent chosen per app is recorded as an open question (Q95). The accent was already to be configurable (first choices, above).

## Refinement, 2026-12-16: the selection in sidebars and tables stays a neutral fill, for now

Asked to choose between a neutral fill whether or not the list has the keyboard focus, and the macOS way (the accent while the list has the focus, a gray otherwise) (T027), the owner: "Let's do neutral for now. But we'll do work on colors later anyway, so that might change then." The neutral fill was already the default. The macOS variant stays in the code, switchable, until the color work.

## Refinement, 2026-12-16: toolbar icon buttons are filled

Asked to choose between a fill like a standard button and a bare button with no fill until pressed (T028), the owner: "Filled. But we might also want to support button groups, where the fills merge and a small separator is added." Filled was already the default. The bare variant stays in the library as a variant; the owner said earlier that both styles may be needed once apps are built.

The button group is a "might", not a decision: it is queued as a component to build and show in the canvas (T047), as the segmented groups of toolbar buttons in classic macOS (D63).

## Refinement, 2026-12-16: table rows are 24 pt, with no alternating background

Asked in the task board's app (T029), the owner kept the defaults: rows of 24 pt, as measured on AppKit's table view, and no alternating row background. The alternating variant stays as a prop of the table.

## Refinement, 2026-12-16: the text caret is drawn in the accent, at the height macOS draws it

Asked about the caret's color and whether it fades in when a field takes the focus (T030), the owner chose the accent color and wrote: "Let's match macos for the behavior, and let's also match macOS for height. Or caret might be a little too tall right now." The caret was drawn in the text color over the whole line box.

Decided by this: the accent color, and the height macOS gives the caret for the same text (to be measured again against the text itself, not our line box; T048). Not yet clear, and asked again in the inbox (T030): the option chosen says the caret appears at once when a field takes the focus, while the note says to match macOS, which fades it in over 250 ms.

## Refinement, 2026-12-16: the caret appears at once when a field takes the focus

Asked the one point left open (T030), the owner: "Appear at once; Are you sure macOS fades the first appear on focus? That's not what it looks like to me." So the caret appears at once. Our note that macOS fades it in over 250 ms on focus came from one measurement in the macOS test VM and is doubted by the owner; it is measured again with the caret's height (T048) and the note corrected if it was wrong. The decision does not depend on the result.

## Refinement, 2026-12-17: scrolling is ours, with the physics of a native Mac list

The canvas showed four lists side by side on macOS ("Scrolling: compare"), with a native AppKit list in its own window for reference: A, our own glide and bounce; B, the system's glide with our bounce at the ends; C, the system's glide with no bounce; D, our own scrolling with the glide, the stretch under the fingers and the return to the edge that a native Mac list draws, measured from AppKit (`kit/docs/macos-scrolling-values.md`). Asked which feels right (T020), the owner chose D: "ours, with the glide, stretch and return measured from a native Mac list".

- **What it means.** One scrolling for every scrolling element: our own code (the system's momentum events are not used), with a native Mac list's glide, stretch and return. It is the default; B and C, which lean on macOS's own momentum, are not taken further.
- **Why this one.** The owner's choice after trying the four against the native list. It also fits what was asked before: match macOS as closely as we can, in code that is ours and so runs the same on Linux.
- **What it costs.** The weakest number is the launch (the speed a glide starts at from the finger's last movements): it is fitted, not read, and is checked again against recordings of a native list. The glide is shorter than the system's momentum events would carry a list, as a native list's is.
- **Open.** On Linux the touchpad's scroll deltas arrive without the acceleration macOS applies before we see them, so the same hand would launch shorter glides there. Whether to accept that, give our compositor an acceleration curve, or add a gain is the owner's to decide when the desktop runs on our image (Q97).


## Refinement, 2026-12-18: every menu row is 24 pt, and four smaller rules for menus

This reverses the refinement of 2026-12-16 above ("a menu row is 28 pt", T021). After using menus of both sizes in the desktop prototype, the owner asked for one size everywhere (T125): "All the drop downs now should have the smaller item size that we decided on that is aligned with the regular control size." The same for the select's list ("with the items having the small drop down style so that they match the select size") and for context menus ("they should use the small size"). The 28 pt row had been chosen two days earlier from two samples side by side, with no reason given; the reason given now is alignment with the regular control size, 24 pt.

- **Every menu row is 24 pt,** with 13 pt text on an 18 pt line: menu-bar menus, context menus, menu buttons and the select's list. The 28 pt row is removed, not kept as a variant. A select's list takes the size of its trigger.
- **A select opens over its trigger,** the chosen row over the trigger's text, "like on macOS".
- **Menu-bar menus switch while one is open:** moving the pointer to another title of the bar opens that title's menu, "as if we had clicked on the other item, like on macOS". The owner: "That's standard behavior." It is one of the two places where hovering changes something (the other is a menu row's highlight); the rule that controls do not change on hover is otherwise unchanged.
- **Shortcuts in menu rows are lighter,** drawn in the tertiary text token: "the shortcuts should be a little bit lighter, the font, using one of our standard tokens." Cost accepted for now: that token's contrast on the menu's material is about 2.1:1 in the light appearance and 2.7:1 in the dark one, below the 4.5:1 we hold body text to. A shortcut is a hint that is also reachable another way, but whether a token between secondary and tertiary is wanted is open, and is the owner's to say after seeing it.
- **A submenu sits 1 pt from the row that opened it:** "Maybe have like one pixel in between."
- **A tooltip is 24 pt high,** the regular control size ("the tooltips should align their size on the regular control size"); the shortcut keys inside it keep their size.

Where the detail lives: `kit/design/components.md` (menus, select, tooltip) and the components themselves in `kit/packages/components/src/`.

## Refinement, 2026-12-18: no change on hover is a principle, not an absolute rule

The owner, on being told that this rule ruled out a close button that appears under the pointer on a notification: "No-hover is not a 100% rule. More of a general design principle. Notifications are not "normal" UI anyway."

So "nothing changes on hover" is the default for ordinary controls (buttons, fields, switches, links, rows of a list), and it is where a design starts. It is not a ban: a surface that is not an ordinary control, a notification for one, may show something under the pointer where that is the better design. The exceptions made before this (a menu row's highlight, menu-bar menus switching while one is open, a sidebar row's disclosure button, the window controls' glyphs) were this principle at work, and need no longer be read as a closed list. A new use of hover is still said out loud when it is proposed, with its reason, so that the owner sees it; it is not added quietly.

Which surfaces count as "not normal" beyond notifications was not said, and is judged case by case.

## Refinement, 2026-12-18: tabular figures only where numbers must line up

The owner, after asking why the 1 in a sidebar's counts looked different: "For now, let's try to only use tabular nums when it's _really_ needed. Like when numbers are one above the other and need to match. We'll decide later if we do something about the 1."

The cause is the font: Inter's tabular figures keep every digit's shape and center it in a wider cell, except the 1, which is a separate, wider glyph (about twice the ink of the normal 1). So figures are proportional by default, and tabular only in a true column of figures: a table's number cells, a code view's line numbers, a column of live values. Taken out the same day: the counts at the end of sidebar and list rows, the list's badge, the Tasks app's group counts, times, task numbers and list markers. What to do about the tabular 1 itself (another font feature, a drawing of our own, equal spacing done by the renderer) is not decided.

## Refinement, 2026-12-18: line heights are macOS's (D98)

The line heights this record's type scale carried (13 pt text on an 18 pt line, and the others in the same proportion, which the menu row above still names) are superseded by [D98](D098-text-lines-as-tall-as-macos.md): a line of text is as tall as macOS makes it for the same font and size (13 pt on 16, 12 on 15, 14 on 17). The sizes themselves, the rule that a line height is a whole number of points, and the heights of rows and controls (a menu row stays 24 pt) are unchanged. The owner tried the two scales side by side in the canvas and said: "Yeah the new line heights are good." Since 2026-12-18 they are the only ones in the framework (task T212).
