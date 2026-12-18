---
id: T207
title: Text selection over several lines: how macOS does it, and options
status: in-progress
owner: selection agent
area: kit
created: 2026-12-18
updated: 2026-12-18T22:43Z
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
- 2026-12-18T22:40Z Started (selection agent). Branch kit/t207. A field's line goes in the control scale as fieldLine (15, 16, 17 pt at 12, 13, 14 pt text); buttons, labels and menus keep line. caret_height.py extended first, on the old line, to read each text area line's box against its caret and the selection's bands, with four- and five-line areas at small and large too; remote run 20261218-224019-3d4a measures the old line at scales 1 and 2 before the change.
- 2026-12-18T22:42Z Change of plan from the owner (via the coordinator): 'Could we match the macOS line heights at a same given font size?' and 'ANd revert the carret/selection changes, so that they again match line height.' Now: fields' line 15/16/17 (scale fieldLine, kept); in kit, the caret is again the line box (T048's baseline hanging off) and a line's highlight is again its line box (selection_follows no longer asked for); renderer untouched. caret_height.py to hold caret and highlight against the line box.
- 2026-12-18T22:42Z The owner, 2026-12-18, after the table of our line heights against macOS: "Could we match the macOS line heights at a same given font size?" and "ANd revert the carret/selection changes, so that they again match line height." So the caret and the highlight go back to being the line box (what T048 and T181 turned on is turned off in the backend; the renderer keeps the abilities, unused), and the fields' line is the font's own. The agent has the change. Matching macOS's line heights for all text is T208.
- 2026-12-18T22:43Z Built per the new plan on kit/t207 (9eaa0492, [skip ci]): scale.ts gains one field, fieldLine (small 15, regular 16, large 17); TextInput, TextArea (and so SearchField) use it; --caret-extent is 1 (the whole line box; 'font' still works); the backend no longer asks for selection_follows; renderer untouched. caret_height.py now judges the caret against the line box (it held it to AppKit's 12/13/14 + 3 about the baseline, within half a point, before) and gains per-line checks in four/five-line areas at all three sizes. Remote run 20261218-224336-08bc measures at scales 1 and 2.
