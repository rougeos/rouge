# The design language

The look of our framework's component library, written for someone who will never see the app it comes from. It starts from the core components of a reference desktop app the owner pointed to (D60, spec 13 section 8); only the look and the generic components were taken, described in our own words.

| File | What it holds |
| --- | --- |
| [tokens.md](tokens.md) | Every token with light and dark values, and where each is used |
| [theme.css](theme.css) | The same tokens in Tailwind v4 `@theme` form, for our compiler and the editor |
| [components.md](components.md) | Each component: anatomy, variants, states, behaviour, accessibility; the build order |
| [inventory.md](inventory.md) | Everything the library needs, first set and later, with the core primitives each needs |
| [gaps.md](gaps.md) | What our styling vocabulary can draw today, measured class by class, and what to add |
| [gray.md](gray.md) | Where the interface's gray comes from, measured surface by surface, and the switches that try other looks (T127) |
| [status-items.md](status-items.md) | The menu bar's status items and the menus they open: what macOS, Windows and GNOME show, what we would show, what each needs from the base system; a proposal for the owner (T193) |
| [cursors.md](cursors.md) | Open pointer cursor sets reviewed beside macOS's, with a shortlist; the comparison page is built by `cursors/fetch.mjs` |
| [icons/](icons/README.md) | The icon research (a record; D68 decided the set) and the drawings our icon package is generated from: the filled twins in `icons/lucide-filled/`, our overrides in `icons/overrides/` |

## The character of the look

**Quiet, dense and neutral.** A desktop tool, not a web page: 13 px text on 18 px lines is the default everywhere, controls are 26 px tall (24 to 32 by size), rows in menus are 28 px, and spacing works in 4 px steps with half and quarter steps where optics need them. Almost everything is grey; colour is reserved for one warm yellow accent and four status hues.

**Surfaces separate by tone and hairline, not by borders and boxes.** Content sits on near-white (or near-black) planes that differ by a few percent. Controls have no borders at rest: a button is a faint tint, an icon button is nothing until hovered. What floats is marked by three things together: a 0.5 px hairline, a soft shadow, and for popups a frosted material (80% surface over a heavy blur). Fields are the exception: a 1 px border that darkens on focus.

**Translucency is structural.** Fills, lines and text are black or white at an opacity, never fixed greys, so a control looks the same over a white page, a tinted bar or the window's blurred material. On opaque surfaces text switches to solid greys that match.

**State is a ladder.** Each interaction step raises a control's fill by one rung (3, 6, 10, 15% in light). A selected control starts one rung up. An open menu's trigger looks pressed. Disabled is a uniform fade. Hover changes ink as well as fill: resting icons are secondary and become primary.

**Little motion, all of it purposeful.** Buttons and menus change state instantly; popups appear and vanish without animation; dialogs fade in with a 2% scale in 150 ms and leave in 120 ms; only the switch overshoots. Shape and position changes use two gentle springs (about 3% and under 1% overshoot). Loops exist only to show waiting.

**Focus is visible only when it matters.** A 2 px half-strength accent ring appears for keyboard focus, never for clicks. Fields show focus by their border instead. Focus returns, without a ring, to where it was when a popup or dialog closes.

**Soft geometry.** Radii are generous for the size (10 px on a 26 px control, 12 on popups, 20 on dialogs), nested radii stay roughly concentric, and where the engine allows, corners are continuous curves rather than arcs.

**Native manners.** The arrow cursor on controls, no selectable text in the chrome, the platform's own fonts, the platform's notation for shortcuts, and the operating system's own context menu.

## Principles we can infer

1. **Tokens, not values.** Every colour, layer and duration is a named token; components never pick a raw number for stacking or a raw grey.
2. **One accent, derived.** Hover and pressed shades come from the accent, so one value recolours everything accented.
3. **Whole pixels.** Line heights are lengths, sizes are chosen so boxes land on whole pixels, and labels get a half-pixel optical lift.
4. **Icons are labelled.** An icon-only control must have a label, which is also its tooltip.
5. **Fields and buttons line up.** Fields come in the button heights, so a row of both aligns.
6. **Popups share one surface.** Menus and selects are the same popup with the same rows and columns; only the role differs.
7. **Overlays are controlled and polite.** A dialog asks its owner to close; Escape in a field stops at the field; dismissal never steals focus the user has moved.
8. **Commands, not handlers.** Buttons and menu items can be bound to app commands, which give them a title, a shortcut shown in their tooltip, and their action.

## What is unresolved

Things the reference does inconsistently:

- Popup hairlines use `line-1`, the dialog `line-2`, tooltips `line-1` in light and `line-2` in dark.
- Durations vary by component without a scale (100, 120, 140, 150, 250, 300 ms), and only the dialog animates among the overlays.
- The banner uses Tailwind's amber palette directly instead of tokens (we added notice tokens).
- The switch declares a colour transition twice, once with a class name that does not exist.
- The shortcut and check columns of menu rows rely on a grid with shared columns, the only grid in the core.

Web-only choices that need a decision for a native platform (as listed on 2026-12-15; where one has since been decided, it says so):

- **Fonts.** The reference uses the platform's system fonts, which on macOS cannot be shipped elsewhere. Our OS needs an open font (tokens.md lists candidates), and the 13 / 18 scale must be checked against it. *Decided (D62): Inter for the interface, Fira Code for code.*
- **Window chrome.** The reference sits in a macOS window with inset traffic lights, under-window vibrancy and drag regions. Our OS has no such chrome to borrow: the window frame, title bar, controls and material are ours to design (spec 02). *Decided (D62): our own frame, the controls at the top start; built as `WindowFrame` (`packages/components/src/Window.tsx`).*
- **Scroll bars.** Hidden in popups and tab strips, the platform's elsewhere. We draw our own on Linux; their look is not defined by the reference. *Since built: our own overlay scroll bar, to the numbers measured on AppKit's (spec 13, section 10; `kit/docs/scrolling.md`).*
- **Text selection.** Off in the chrome, on in content, accent-tinted. Our core must offer the same defaults.
- **Focus rings.** The web engine's keyboard-versus-pointer heuristic decides when the ring shows; our core must make that decision itself.
- **Materials.** The popup frost is a backdrop blur of the window's own content; blur of what is behind the window needs a compositor protocol on our OS. *Still open (T061, Q96).*
- **Context and app menus.** The reference uses the operating system's native menus. On our OS there is no native menu to use: the drawn menu becomes the context menu too. *Since built: `ContextMenu` in `packages/components/src/menus.tsx`; the desktop has a global menu bar (D80).*
- **Corners.** Continuous corners are part of the look where available; the renderer's support is not known. *Decided (D62): a per-element choice, `corner-continuous`, used by all our components; the renderer's curve is patched on our fork.*

## Decided by the owner (2026-12-15, D62 and D63)

- **Fonts:** Inter for the interface; Fira Code with ligatures off for code. Both for now. The 13 / 18 scale is to be checked against Inter.
- **Accent:** the warm yellow stays for now, and the accent is configurable by the user.
- **Primary buttons:** the split stays for now: the primary text button is monochrome, the primary icon button is accented.
- **Motion:** menus and tooltips get a short fade; dialogs get a little more motion than the reference has. Both to be tuned in the canvas.
- **Select:** opens below its trigger; the macOS placement (over the trigger, at the selected item) is built as well, so both can be compared in the canvas.
- **Hover:** controls do not change on hover, as on macOS; to be judged in use. This replaces the reference's "hover changes ink" and removes the first rung's hover use for controls. An item under the pointer in an open menu is still highlighted: that is tracking the selection, not a hover style. A row in a list, table or sidebar does not react to the pointer, as on macOS, and no control appears only on hover (the orchestrator's reading of the rule, put to the owner on 2026-12-15). One exception, asked for by the owner on 2026-12-16: a sidebar row reveals its disclosure button while the pointer is over it (and while it has keyboard focus).
- **Focus rings come from the keyboard only** (owner, 2026-12-16: "focus rings should never appear on click (except for text inputs), they should only appear through keyboard selection"). A pointer press never draws a ring, whatever the last input was and however focus then moves; a text input shows its focus however it arrived. A sidebar never draws a ring around itself: the ring is on the row the keyboard is on ("don't have a focus ring on the whole sidebar, only on a row").
- **No focus ring where the selection already shows the focus** (owner, 2026-12-18: "For item lists that have a very clear keyboard focus state already (the item selection becomes accent when focused) we don't need the list to have an outline on keyboard focus"). A list, table or sidebar in the `accent` look, whose selected rows turn to the accent while it has the focus, draws no ring on a selected row (and none around itself while a row is selected). It follows from the look (`selectionShowsFocus` in `selection-look.ts`), not from a setting per list. In the `fill` and `tint` looks the selection looks the same with and without the focus, so the ring stays. Where the keyboard's row is not selected (the cursor moved off a selection), the ring stays on it. A focused list with no row selected has no row that shows the focus, so it keeps the ring around itself that it has today: the renderer's default ring (AppKit's, 3 pt in the system's blue), not the `focus-ring` token (put to the owner, T164).
- **Press:** a pressed control does not shrink, sink or move, and does not pop on release (owner, after using the canvas: "I never asked for the buttons to recess on press"). A press changes the fill, and the ink where a component says so, and nothing else. The change is not animated, down or up: it lands in the frame of the press and lifts in the frame of the release (owner, 2026-12-15: "Right now the pressed state is animated. Let's have it not be animated for now.").
- **One control scale.** Every control that sits in a row with others (button, icon button, text input, select, segmented control, and the ones to come) offers the same named sizes, and at a given size they have the same height, corner radius, text size, icon size and padding rule, defined once as tokens. An icon button is a square of the button's height. The reference app's sizes grew per component (a button had four, an icon button five, a text input three, not all the same heights); ours do not (owner, 2026-12-15: "Let's also make sure that the control scale is more consistent than in [the reference app]. Let's have the same sizes for iconbutton, button, text inpout, select, etc."). The scale itself (how many sizes, which heights) is shown in the canvas for the owner to settle.
- **The scale is 20 / 24 / 28** (owner, 2026-12-16: "let's do the macOS sizes of 20/24/28, with the 20 controls at font 12px"): small, regular and large controls are 20, 24 and 28 pt high, the heights measured on current macOS; text is 12 pt at small. The choice is provisional ("I'm still 40% on the fence, so I might come back on this size decision"), so the other two candidates (22 / 26 / 32 and the classic 16 / 20 / 28) stay in the code and in a comparison entry of the canvas. The checkbox's and radio's boxes were too big at regular and large in the first drawing of this scale (16 and 18 pt) and are being corrected against the platform's. Kept by the owner when asked again the same day (T035); no longer provisional.
- **Focus ring:** one ring for every focusable component, the accent at half strength, 2 px, no offset; controls show it for keyboard focus, text fields however focus arrived. An opaque, darker ring was tried for contrast and the owner rejected it (2026-12-16: "That's way too strong. I want the previous one."). Its contrast is below the usual 3:1; that is looked at again in the accessibility pass.
- **Buttons at rest (D62 as refined):** an icon button carries a standard button's background at rest, since nothing changes on hover to show it can be pressed (owner, 2026-12-15: "Like pre-liquid glass macOS. So we can try that."). Borderless text buttons follow the same rule. The bare style of each is kept as a variant until apps show whether both are needed.
- **What still moves:** the window controls show their glyphs while the pointer is over them, the one change on hover; the switch's thumb keeps its travel animation, the one animated state change, and its track's colour fades between the off fill and the accent over the same 250 ms, without the thumb's bounce, both ways and from the keyboard too (owner, 2026-12-16: "the accent color of the switch should fade").
- **Text caret** (owner, 2026-12-16: "can we match the macOS cursor: rounded + fade in and out."): as measured on macOS 27: 2 pt wide with fully round ends, the whole line box tall; solid while typing and for 0.65 s after any key, then once a second fades out in four held steps over 150 ms, stays hidden 200 ms, fades in the same way and stays solid 500 ms; hidden while text is selected or the window is not focused. Tokens `--caret-*` in [theme.css](theme.css); measurements in [docs/caret.md](../docs/caret.md). Its colour (macOS draws it in the accent; ours is the text colour) is the owner's to decide.
- **Keyboard:** Tab reaches every control (owner: "Every control."), except the window controls and the accessories inside a field.
- **Labels:** buttons and settings use title case ("Do Not Disturb").
- **Switch or checkbox:** a switch where the change applies at once, a checkbox in a form that is submitted; the two are not mixed for the same kind of setting in one list.
- **Names in code:** American spelling in everything a developer writes against (`color`, `center`, `onMinimize`).
- **Scrolling:** the framework's own scrolling physics (edge resistance, bounce, the return to the edge, momentum) match macOS as closely as we can make them (owner: "Bounce scroll is a little too loose. Let's make sure we match macOS as much as possible"). Fitted against traces of a real AppKit scroll view, not by eye. Chosen in the canvas against a native list (owner, 2026-12-17, T020): our own scrolling with the glide, the stretch under the fingers and the return to the edge of a native Mac list, measured from AppKit; the system's own momentum is not used, so it is the same code on Linux.
- **The desktop:** a global menu bar at the top of the screen with the focused app's menus, a dock at the bottom, window controls at the top start (D80; owner, 2026-12-17, chosen in the canvas between two layouts: "we'll start with a mac layout. We might offer a choice of different layout at a later point"). The bar's and the dock's sizes, colors and materials in the prototype are the agent's and open to comments.
- **No entrance animation by default; frame-perfect is the baseline** (owner, 2026-12-15: "In general, I don't want entrance animations unless really needed. I prefer frame perfect UI as the baseline"). A screen, a list, a row, a filter's results, a popup: each appears complete in the frame in which it appears, with no fade, slide or scale, unless a specific motion has been judged to be needed and is listed here. The rule came from a list whose rows slid up when its page opened and when its filter changed ("The opacity animation is okay, but it also moves vertically for no reason"); the stricter wording followed the same day. Motion that remains is motion that explains a change the user caused or must notice: a switch's thumb travelling, a layout animation that moves only what the change moved, a spring following a finger. And the order is fixed: "Animations are added once we have consistent, high performance, frame perfect UI"; until then none is added, and the work goes into exactness and speed. This narrows the earlier line on menus, tooltips and dialogs above: their fades are no longer the default; entrance and exit motion for dropdowns, dialogs and tooltips may be added later, once the foundation is rock solid.
- **Lists do not animate for now** (owner, 2026-12-16: "the list animations (new items/removed items/moved items) are buggy. Either we do no animations at all for now, or we need to properly fade in/out the new/old items, and properly move the items, even when scroll moves at the same time."). An added, removed or moved item is at its final place in the first frame that shows the change (T044). When list animation is built (T045) it is opt-in and meets that bar: new items fade in, old ones fade out, kept ones move, also while the list scrolls. Identity is the React key (owner: "we should respect react keys to know when to keep or not. If the parent list is a different key/gets remounted, there should be no animations at all."): the same key is the same item, and a list that is mounted, remounted or given a different key shows its items at once.
- **Our own message bubbles are a tint of the accent** (owner, 2026-12-16, T022: "We use a variant of the accent."): the accent at 30% in the light appearance and 60% in the dark one, with the primary text color, as the reference app does. Theirs stay on a fill.
- **A sidebar row is 28 pt** (owner, 2026-12-16, T026).
- **Shadows:** judged on screen, not from the numbers: the first menu shadow read as "way too strong" to the owner. Each shadow token is checked against an independent rendering of the same values before its strength is tuned.
- **Corners:** curvature-continuous corners are part of the look and must be supported by the renderer. They are a styling choice an element makes (the `corner-continuous` class), not the framework's default for every app: a plain `rounded-*` stays a circular arc. Every component of ours makes that choice (owner, 2026-12-15: "curvature continuity for the corners should be a choice. Not the default for all apps. I mean the styling prop. All our components will use it").
- **Window frame:** ours, designed now, in the manner of the macOS frame: three window controls at the top left in the accent colour, each a step lower in brightness so they can be told apart.
- **Icons (D68):** Lucide, with filled twins we draw ourselves and our own drawings replacing individual Lucide icons where they fall short (an override takes precedence over Lucide's icon of the same name). For now. The twins and the first corrections are in [icons/lucide-filled/](icons/lucide-filled/README.md). On a display at scale 1, icons are fitted to whole pixels (owner, 2026-12-16; how is T041's first step).
- **Behaviour:** the core of Apple's interface guidelines for macOS from before the Liquid Glass redesign is the reference for how controls, menus, dialogs and windows behave. Usability comes before effect.

The files in this folder were written before these decisions; where they describe hover changes, Lucide, system fonts or instant popups, the decisions above take precedence until the files are revised.
