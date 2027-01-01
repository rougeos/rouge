---
id: T3076
title: Clipboard: an app puts files on it and reads what is there
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T18:57Z
---

## Goal

Files gets Copy and Paste for files (T3072). Today an app can only put text on the clipboard, and cannot read it (`kit/crates/core/src/protocol.rs`, `kit/packages/react/src/copyText.ts`). So Files has to remember by itself what was copied: after a person copies a text elsewhere, Paste in Files would still paste the files, and a file copied in Files cannot be pasted into another app.

The smallest example: `native.copy({ files: [path], text: name })`, and `native.readClipboard()` that answers `{ files, text }`.

By reading: the renderer has `text/uri-list` both ways, and the compositor lets an app read right after a press (`desktop/compositor/src/pasted.rs`). Files runs outside the sandbox, so paths are enough for it. An app in the sandbox needs the portal for files (T1627); that comes after.

## Done when

- [ ] An app puts files with a text form on the clipboard, and reads files or text from it for a press or a command being handled, and not at any other time
- [ ] Files copied in one app are pasted in another, in a check with real keys on both processors
- [ ] A menu can say whether there is something to paste without reading it

## Log

- 2027-01-01T16:14Z Taken by Kit for desktop 94. The interface is settled with Apps: native.copy with files, native.readClipboard for a press or a command only, useClipboard for what a menu asks. Begins when one of the running pieces is done
- 2027-01-01T16:52Z started
- 2027-01-01T16:52Z Given to an agent on kit/t3076-clipboard, from desktop 93's branch. First: whether the renderer's list of files works for the clipboard and not only for dragging
- 2027-01-01T16:58Z First code on kit/t3076-clipboard: by reading, the renderer carries a list of files both ways; a trial in a hosted job is next
- 2027-01-01T17:41Z Trial under our compositor in a hosted job: files copied in one instance are read in a second, by key, menu and button; no renderer patch needed so far. Checks for order, refusals and a program of another kind are being run
- 2027-01-01T18:57Z Checks in hosted jobs on both processors pass: files copied in one instance are read in another with real keys, both orders with a program that is not ours, refusals, long and bad lists, a source that never answers; each condition broken on purpose once turned its check red. The full kit run is on the branch head. On macOS reading works; that other apps get the copied files is still being looked at
