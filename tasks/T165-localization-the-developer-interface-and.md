---
id: T165
title: Localization: the developer interface and the tooling, proposed for the owner's review
status: queued
owner: localization agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:04Z
---

## Goal

The owner, 2026-12-18: "For localization, I want to review the API before we ship anything. I want a devX where we can just specify components directly with an enlish text, and have tooling that can generate the translation files from this, so that agents can then just fill the files with other languages. Something like: <Tr>Hello</Tr> Or <Tr id=\"hello-message\">Hello</Tr> in cases where an ID makes sense. Similar to how js-lingui works. I'm not set on component name, so let me know if you have better. And feel free to also review the leading react frameworks. There might be better ways since JS lingui that I don't know about. I haven't been following the space." A proposal for the owner to review, and nothing shipped: the interface a developer writes (TSX and Rust), the tooling that makes the translation files, and the files themselves.

## Done when

- [ ] A survey of the leading ways to localize a React app today (the one the owner names and at least five others, the compile-time ones included), each read from its own documentation and source at a stated version: what a developer writes, how messages are extracted, the file format, plurals and rich text, what it costs at run time, how it is maintained; a table, and what each does better than the owner's sketch
- [ ] A proposed interface on the owner's sketch, written as real code for the cases an app meets: plain text, values inside a sentence, components inside a sentence, plurals and choices, dates and numbers, text that is not an element (an accessible name, a menu item, a window title), an explicit id and a note for the translator; in TSX and in Rust, with names proposed for the component and its siblings and the reasons
- [ ] The tooling proposed: how messages are found in the source and written to files, how an id is made when none is given, the file format (chosen so that an agent can fill it and a check can prove it complete and well-formed), what happens to a changed or removed message, pseudo-localization, and what runs when the app is built against what runs when it starts
- [ ] How it fits what exists: D75's rules, the component library's own strings, start and end in layouts, the style compilers' build step; what would have to change
- [ ] The decisions that are the owner's listed as questions with a recommendation each; nothing built beyond a throwaway spike if one is needed to prove a point; the proposal in kit/docs/proposals/ and read by the coordinator
