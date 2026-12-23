---
id: T791
title: Notes — Let the editor fill its pane and return to the saved caret
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T12:12Z
parent: T496
---

## Goal

The Notes sample in T496 uses TextArea with a fixed maximum line count. At 860 × 550 the field ends midway down the document pane. Resizing leaves a large gap. A new note also needs focus without a second click.

## Done when

- [ ] Try a document field that follows the available height and scrolls internally. Let Notes move focus to a new note.
- [ ] Expose and restore selection and scroll position per note without applying late changes to another note. Review the design with Apps before visual checks.
