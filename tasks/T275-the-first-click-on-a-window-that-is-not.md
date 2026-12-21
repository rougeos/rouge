---
id: T275
title: The first click on a window that is not active: does it act, or only bring the window forward?
status: in-progress
owner: first-click research agent
area: kit
created: 2026-12-21
updated: 2026-12-21T02:43Z
---

## Goal

Owner, 2026-12-21: 'One thing to explore: whether windows that are unfocused accept the first click right away, or is the first click only to focus, and doesn't actually perform an action. I have a feeling macOS is a little all over the place for this. Can you have an agent do some research of different systems/OSes/Apps, and then present me with a choice?'

## Done when

- [x] What other systems and apps do with a click on a window that is not the active one, from their documentation and guidelines, with where they are inconsistent
- [x] What our compositor and our framework do today, and what each option would take in each
- [x] Options with pros and cons, and a recommendation
- [ ] The choice put to the owner
- [ ] The choice recorded as a decision and placed in the plan as the work it implies

## Log

- 2026-12-21T02:32Z started
- 2026-12-21T02:33Z Research started: two web-research passes (macOS and toolkits; Windows, Linux and others) in parallel; reading the compositor and the framework meanwhile
- 2026-12-21T02:34Z Code read: the compositor raises and focuses a window at the press, then delivers that press to the app (state.rs button_input); its own frame buttons raise at the press and act at the release; scroll goes to the window under the pointer without raising; the framework follows activation only for inactive: styles, and its renderer's windowing library accepts the first click on macOS by default
- 2026-12-21T02:41Z Research back: macOS decides per view (acceptsFirstMouse, default no; buttons and sliders yes), its guidelines list what may and may not act, and Apple's own apps differ; Windows, GNOME, KDE (default), sway, Xfce and ChromeOS all pass the first click; KDE alone offers swallowing it as a setting. Writing the proposal
- 2026-12-21T02:43Z Proposal committed on kit/t275-first-click (b8de51bc): desktop/compositor/docs/proposals/first-click.md. Options A (every click acts, today), B (first click only brings forward, every app), C (our apps: frame and toolbar act, content waits; other apps: every click acts), D (our apps: everything acts except selection, caret, links, destructive). Recommended C, with side answers and a draft question in section 9. Not marked done: for the coordinator
- 2026-12-21T02:43Z checked: What other systems and apps do with a click on a window that is not the active one, from their documentation and guidelines, with where they are inconsistent
- 2026-12-21T02:43Z checked: What our compositor and our framework do today, and what each option would take in each
- 2026-12-21T02:43Z checked: Options with pros and cons, and a recommendation
