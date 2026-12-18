---
id: T161
title: Components: everything written to the one structure, styled through Tiwi (D94)
status: in-progress
owner: component structure agent
area: kit
created: 2026-12-18
updated: 2026-12-18T06:57Z
---

## Goal

The owner, 2026-12-18, on reading the code examples: "Neither of the code examples use Tiwi. Have we not been using Tiwi at all? It was part of the design to have tiwi in both TSX in rust. Look at [the reference app] and [its working rules] to understand how I like to structure components, and update all of our components to match if needed." Decided as D94; the rules are kit/docs/component-style.md. Every component file under kit/ (the library, the apps, the prototypes, the canvas) is converted to them, in stages that change no picture and no behaviour, landed between other work, and a check keeps new code to them.

## Done when

- [ ] An audit: every component file against every rule, as a table of counts, and a plan in small stages ordered so that files other branches have in flight come last
- [ ] A check in the unit job fails on a file that breaks a rule a machine can judge (the three sections in order, class strings in JSX, bare-adjective booleans in a props interface, spread props, static-property parts, more than one exported component in a file), with a list of files not converted yet that only shrinks
- [ ] The component library converted: every file to the structure, booleans as predicates, one component a file named after it, Row and Column without gap and align props; every caller updated in the same stage
- [ ] The apps, the prototypes and the canvas's own code converted; the list of files not converted yet is empty and the section 'Not converted yet' is removed from the rules
- [ ] Each stage proven: the pictures of every entry identical before and after, the behaviour checks unchanged and passing; each workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T06:57Z started
