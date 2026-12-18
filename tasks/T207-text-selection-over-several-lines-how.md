---
id: T207
title: Text selection over several lines: how macOS does it, and options
status: in-progress
owner: selection agent
area: kit
created: 2026-12-18
updated: 2026-12-18T22:35Z
---

## Goal

The owner, 2026-12-18, on the change of T181: "You've fixed the text selection height so that it matches the cursor, but now multi line selection looks weird. I explicitely called that out. Can you first analyze how macOS does it (cursor size vs selection size vs. multiple selection) and present options? Also, is it a line height problem?" Analysis first, options to the owner, then the chosen one built.

## Done when

- [x] The analysis and the options given to the owner (macOS: caret, highlight and line are one height on every line; ours: a 16 pt caret on 18 pt lines)
- [ ] The owner's choice built, shown first as a compare in the canvas if it changes what they have seen, and proven on main's run

## Log

- 2026-12-18T22:25Z started
- 2026-12-18T22:25Z Analysis, from T181's measurements in the macOS test VM (kit/docs/caret.md, 'Selection'): in AppKit the caret, a line's highlight and the line itself are one height, always. A field or a text view at the font's own line height: 13 above and 3 below the baseline for 13 pt, 16 pt, for all three. A text view with 18 pt lines: the caret is 18 pt too (15 above, 3 below), and every line's highlight is 18. Several lines: equal bands, one rectangle for the middle lines, no gap, and a line whose selection goes on past its end is highlighted to the container's edge. Ours since T181: a 16 pt caret on 18 pt lines; the first selected line's highlight is 16 pt and each later one 18 pt (its own 16 plus the 2 pt above it), so the bands are unequal and the text sits at the bottom of each later band; each line's highlight is a rounded rectangle, which leaves notches where two meet; and a highlight ends at the line's last character. So yes, it is a line height matter: macOS has nothing left over between caret and line, we have 2 pt. Options put to the owner: (1) the caret as tall as the line, as AppKit at that line height; (2) text areas at the font's own 16 pt line; (3) keep caret and lines, highlight the whole line box once a selection spans lines; and, with any of them, square joins and highlighting to the edge.
- 2026-12-18T22:25Z checked: The analysis and the options given to the owner (macOS: caret, highlight and line are one height on every line; ours: a 16 pt caret on 18 pt lines)
- 2026-12-18T22:35Z The owner, 2026-12-18, on the options: "Yes so I think we need to match carret + selection + line height. The question then is whether we should lower the line height on inputs, including textareas, right? Let's try it and see how it feels." Given to an agent on kit/t207: a field's line becomes the font's own (15, 16, 17 pt for 12, 13, 14 pt text), in text inputs and text areas only; single-line fields must not move at rest; a compare of 13 on 18 against 13 on 16 in the fields entry.
- 2026-12-18T22:35Z assigned: selection agent
