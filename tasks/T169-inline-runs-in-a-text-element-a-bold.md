---
id: T169
title: Inline runs in a text element: a bold word, a link, an icon inside a sentence
status: in-progress
owner: inline text agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:29Z
---

## Goal

A text element today holds one string. Localization (D95) needs a sentence with elements inside it: a bold word, a link, an inline icon ("Press Return to save, or read the help."), and it is needed without localization too (spec 13 lists rich text among the gaps to close). The owner, 2026-12-18: "I want to have localization from day one of release, so building and integrating the custom framework will be key." This is the one renderer capability the localization proposal depends on (kit/docs/proposals/localization.md, sections 3.3 and 6.5), so it starts first.

## Done when

- [ ] A short design, read by the coordinator before the wide build: what a developer writes in TSX and in Rust (a text element inside a text element is an inline run), which styles a run may carry, how a run is pressed and focused (a link), how an inline icon sits on the line, how it wraps, truncates and is selected, what the accessibility tree says, and what the protocol and the core carry; nothing specific to the renderer outside the backend crate
- [ ] Built: styled runs (weight, color, size, underline, italic) inside one paragraph that wraps and truncates as one text; a pressable run with the keyboard and a focus ring; an inline icon; in light and dark, at scale 1 and 2, on the software painter and the GPU painter
- [ ] Shaped so that localization can use it: the runs of a sentence can be given as slots whose words are filled in and reordered without a new render from React (the proposal's section 6.5), or it is said plainly why not and what the fallback costs
- [ ] A canvas entry that shows it, checks for layout, pictures, pressing and the accessibility tree, the docs updated; written to kit/docs/component-style.md
- [ ] The workflow run read by the coordinator; landed on main; looked at from the Mac's GPU renderer

## Log

- 2026-12-18T07:29Z started
