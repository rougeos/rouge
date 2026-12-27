# Faint text: two grays, and one fade for what cannot be used (T862)

Answered: "Yes to all the proposed" (the owner, 2026-12-27), with two remarks below. The library
changes on `kit/t862-build`. The drawings are in the canvas
(`Foundations/Faint text`, three entries, branch `kit/t862-faint-text`).

The owner, 2026-12-26:

- "I'm good with your proposals. Though when you say "2.4 light, 3.0 dark", should that be a standard
  color?" It becomes one: "One color for what cannot be used", below.
- "I don't think we should use the accent as text for now. Let's go with black/white." So the
  accents' darker shades are dropped.
- "For when a window is in background, I think the sidebar text too should move to 2nd gray." Added.

- 2026-12-27: "These colors need to be standard tokens, not just arbitrary values used in
  components." Each is a name in `design/theme.css`.
- 2026-12-27: "The shortcut color for a disabled item in a menu is too close to the enabled color."
  A disabled item now fades whole, so its shortcut is as much lighter than its label as an enabled
  one's. Drawn again, and waiting for the owner's yes.

## In short

- The library's third gray, `text-tertiary`, reads nowhere: 2.0 to 2.1 to 1 in light, 2.1 to 2.7 in
  dark. Body text needs 4.5 to 1 (WCAG 2), large text 3 to 1.
- No third gray can both read and look different. 4.5 to 1 takes black at 54 to 58% in light, and
  the second gray, `text-secondary`, is black at 58%.
- So text keeps two inks, primary and secondary. What the third gray drew takes the second. The
  placeholder's own gray goes too.
- The second gray reads on every opaque surface. On the see-through material in dark, over a white
  window, small text in it is 3.8 to 1: a fault of today's that this proposal leaves open.
- What cannot be used takes one named color, `text-disabled`: primary at 40%, in both appearances.
  Nothing else is that faint.
- Words are never in the accent. Yellow on white is 1.9 to 1 today. Icons and fills keep it.
- In a window behind another, the sidebar's names and icons take the second gray, as the title does.

## The numbers

Computed from `design/theme.css`, light / dark, then read from the pictures' pixels at scale 2 for
the places the entries draw: the two agree to within 0.1, but for the menu in dark, which the entry draws
on the canvas's gray and not over a window (6.2 to 6.3 there, 6.6 computed). The Apps review measured 2.12 and 2.54 for
an empty folder, as the pictures give.

| Where the text stands | Primary | Secondary | Tertiary | Placeholder |
| --- | --- | --- | --- | --- |
| A window's content | 17.6 / 16.4 | 5.3 / 6.9 | 2.1 / 2.5 | 4.5 / 6.1 |
| A card, a divided window (`surface-1`) | 17.6 / 15.1 | 5.3 / 6.7 | 2.1 / 2.7 | 4.5 / 5.6 |
| A field, a dialog (`surface-2`) | 16.8 / 12.5 | 5.3 / 6.1 | 2.1 / 2.7 | 4.4 / 4.5 |
| Code (`surface-3`) | 16.3 / 11.8 | 5.2 / 5.8 | 2.1 / 2.7 | 4.2 / 4.2 |
| The toolbar and the sidebar (`chrome`) | 14.2 / 14.5 | 5.0 / 6.6 | 2.1 / 2.7 | 3.6 / 5.3 |
| A grouped panel (`fill-1`) | 16.4 / 15.3 | 5.2 / 6.8 | 2.1 / 2.7 | 4.2 / 5.6 |
| The toolbar's search field (`fill-2`) | 12.7 / 10.4 | 4.8 / 5.4 | 2.0 / 2.6 | 3.2 / 3.7 |
| A selected row (`fill-3`) | 14.4 / 11.1 | 5.0 / 5.6 | 2.1 / 2.6 | 3.6 / 4.0 |
| A selected sidebar row (`fill-3`) | 11.6 / 8.9 | 4.6 / 4.7 | 2.0 / 2.4 | 2.9 / 3.1 |
| A menu over a window's content | 17.6 / 14.5 | 5.3 / 6.6 | 2.1 / 2.7 | 4.5 / 5.3 |

**An inactive window** has the same surfaces, but its selected rows are lighter (`fill-2`: secondary
5.1 / 6.2 in a table, 4.8 / 5.4 in a sidebar). What changes is the ink: the title, the toolbar's
icons and the table's header go to the third gray today, and the sidebar's names stay in primary.
Proposed: all of these in the second gray. A sidebar's headers and names are then the same gray there,
and the headers' weight tells them apart.

**Where secondary falls short, in dark only.** The table's figures are for a window's own opaque
surfaces, and for a menu over a window like them. On the see-through material, what is behind
counts:

| On the material, dark | Secondary | Placeholder |
| --- | --- | --- |
| Over a dark wallpaper | 5.6 to 5.7 | 4.3 to 4.5 |
| Over a light wallpaper | 4.6 | 2.9 to 3.0 |
| Over a white window | 3.8 | 2.3 |

These are the launcher's panel under our compositor, read from its pictures (T1068); the last row
is computed for the panel's color there. A menu over pure white computes to the same 3.8 and 2.3.
In light secondary holds even over black (4.6), and the placeholder does not (2.8).

So the second gray in the placeholder's place helps on the material too: the launcher's "Search"
goes from 2.9 to 4.6 over a light wallpaper, and from 2.3 to 3.8 over a white window, where text
of its size needs 3. Small text in the second gray is at 3.8 over a white window: the launcher's
"Apps" today, a menu's shortcuts and group labels once they take it (2.1 today). **This proposal
does not mend that.** It takes one of three things: primary for that text, a second gray of 68% on
the material, or a material of 84% in dark and not 76%. The last one changes the material's look,
which has a design round of its own.

The lean is the second: 68% on the material only, in dark (4.5 over white). It keeps the rank between a
title and its rows, which primary would lose, and leaves the material's look alone. In light nothing
changes. Its pair is on the third page.

A button on the window's material is the other place (3.9). The library draws primary on it
already; in an inactive window its icon would take secondary, and 3 to 1 is enough for an icon.

**Disabled controls** fade to 40% in light and 65% in dark. Their labels are 2.4 to 2.7 to 1 in light,
and 4.2 to 6.7 in dark, where secondary text is 6 to 7: in dark a disabled button looks like
ordinary secondary text. A disabled row in a list, a table or a sidebar uses the third gray instead,
so there are two ways to look disabled.

## One color for what cannot be used

`text-disabled`: `rgb(0 0 0 / 0.36)` in light and `rgb(255 255 255 / 0.36)` in dark, which is primary
(90%) at 40%. The 2.4 and 3.0 the owner asked about are not two colors: they are this one's contrast on
a button, in light and in dark.

- **A word or an icon** with no surface of its own takes the color: a disabled row, a link.
- **A control with a surface** (a button, a checkbox, a switch), **and a menu's item,** fades whole, by the same 40%, because
  its fill has to fade too. Its label ends within 0.2 of the color's contrast.

Read from the pictures at scale 2, light / dark:

| What | Today | Proposed |
| --- | --- | --- |
| A button's label, an icon button | 2.4 / 5.8 to 6.2 | 2.4 / 3.0 |
| A checkbox's label | 2.5 / 7.0 | 2.5 / 3.2 |
| A sidebar's row, a link | 2.1 / 2.5 | 2.5 / 3.2 |
| A menu's item | 2.5 / 6.4 | 2.5 / 3.3 |
| Its shortcut | 1.3 / 1.9 | 1.8 / 2.2 |

## The accent, never on words

Today the accent as text is 1.9 to 3.9 to 1 in light for all of the nine accents the Settings
prototype offers (T372) but violet. An action's words take primary: 17.6 / 16.4 on a window's content.
Marks, icons and fills keep the accent.

Two places on `main` draw text in it:

- the Tasks app's "latest" badge in a thread, which takes primary;
- a list's unread count, while its row is selected in the accent: the number is in the accent on a
  near-black pill. It reads well (9.1 / 5.9), so this is for the rule and not for the contrast: it takes
  white, as the owner's "black/white" says.

A darker shade of each accent for text in light was drawn first, and dropped by the owner's answer.
The history of the branch keeps it.

## What would change

| Place | Today | Proposed |
| --- | --- | --- |
| A toolbar's subtitle: counts, a page and its zoom | third gray | second |
| A sidebar's headers and counts | third | second |
| An empty list or table; Quick Look's reason | third | second |
| A menu's group labels | third | second |
| A menu's shortcuts | third, at the owner's request (T125) | second |
| The search field's icon | third | second |
| Its placeholder, and every field's | `#767676` / `#8c8c8c` | second |
| An inactive window's title, toolbar icons, table header | third | second |
| An inactive window's sidebar: names and icons | primary | second |
| The code view's line numbers; the light icon button | third | second |
| A disabled row, link or menu item | third, or a fade | `text-disabled` |
| A disabled control in dark | fades to 65% | to 40%, as in light |
| An action's words in the accent | the accent | primary |
| A list's unread count on a row selected in the accent | the accent, on a near-black pill | white |

Two color tokens go (`tertiary`, `placeholder`, with the first one's solid twin) and `opacity-disabled`
is one number. One comes: `disabled`.

**What it costs.** Headers, counts and placeholders are darker than on the screens the owner has
seen. An inactive window differs less from the active one. A disabled button in dark is much fainter
than today: 3.0 to 1 on a panel.

## Guidance for apps

This much needs no answer, because the design notes say it already (`design/tokens.md`: the third
gray is "acceptable for decoration, not for anything that must be read"):

- Text a person may need, a count, a state, an empty or failed folder, a date: `text-secondary`.
- An action's label: `text-primary`, as the Store's newer drawing has "See All".
- `text-accent` never on words in light. On an icon beside a word that says the same, it may stay.
- Something that cannot be used: the control's own `isDisabled`, not a gray chosen by hand.

A folder that cannot be opened is not an empty one: it needs its own words and a way to try again
(T861, T866), whatever its gray.

## Found on the way, not proposed here

- White on the yellow accent, a list's unread count: 1.9 / 2.9. `accent-ink` is there for it.
- The notice's orange text on its band: 3.1 in light.
- The green, amber, red and violet of states: 4.6 to 5.2 on content in light, but 3.7 to 4.1 on the
  toolbar and the sidebar.

## For the owner

1. **The launcher and menus in dark, over a white window:** a second gray of 68% on the see-through
   material only? My pick: yes. Small text there goes from 3.8 to 4.5 or more, and nothing else changes.
2. **Is the rest right as drawn?** The disabled color, the black and white actions and the sidebar of a
   window behind another are new since the first look.
