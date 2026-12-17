---
id: T081
title: Files: its shortcuts against Finder's, on the macOS test VM
status: in-progress
owner: components agent
area: kit
created: 2026-12-17
updated: 2026-12-17T21:40Z
parent: T001
---

## Goal

On the macOS test VM: compare the Files prototype's keyboard shortcuts with Finder's (open, enclosing folder, rename, delete, back and forward, new folder), and report the differences as a table; no change to the prototype without the coordinator. Remove the leftover folder ~/rouge-test/table on the VM.

## Done when

- [ ] Finder's keys read on the VM and compared with the prototype's, reported as a table
- [ ] ~/rouge-test/table removed on the VM

## Log

- 2026-12-17T21:38Z Nothing recorded by the earlier agent on Finder's keys (T001's result says only that Command shortcuts were not verified on macOS). The prototype's keys, from Files.tsx and desktop/menus.ts: open Cmd+O (window-wide) and Cmd+Down (table focused) and a double press; enclosing folder Cmd+Up (table focused; the menu shows it); back and forward Cmd+[ and Cmd+]; new folder Cmd+Shift+N; rename and move to the Trash not built. The macOS test VM does not answer (rex times out, no ping) since about 21:40Z; retrying.
- 2026-12-17T21:40Z Coordinator: the VM is asleep on purpose (disk space being freed). Watcher stopped; nothing more sent to the VM. Both chores left undone, to be handed out again when the VM is back.
