---
id: T3076
title: Clipboard: an app puts files on it and reads what is there
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T23:23Z
---

## Goal

Files gets Copy and Paste for files (T3072). Today an app can only put text on the clipboard, and cannot read it (`kit/crates/core/src/protocol.rs`, `kit/packages/react/src/copyText.ts`). So Files has to remember by itself what was copied: after a person copies a text elsewhere, Paste in Files would still paste the files, and a file copied in Files cannot be pasted into another app.

The smallest example: `native.copy({ files: [path], text: name })`, and `native.readClipboard()` that answers `{ files, text }`.

By reading: the renderer has `text/uri-list` both ways, and the compositor lets an app read right after a press (`desktop/compositor/src/pasted.rs`). Files runs outside the sandbox, so paths are enough for it. An app in the sandbox needs the portal for files (T1627); that comes after.

## Done when

- [x] An app puts files with a text form on the clipboard, and reads files or text from it for a press or a command being handled, and not at any other time
- [x] Files copied in one app are pasted in another, in a check with real keys on both processors
- [x] A menu can say whether there is something to paste without reading it

## Log

- 2027-01-01T16:14Z Taken by Kit for desktop 94. The interface is settled with Apps: native.copy with files, native.readClipboard for a press or a command only, useClipboard for what a menu asks. Begins when one of the running pieces is done
- 2027-01-01T16:52Z started
- 2027-01-01T16:52Z Given to an agent on kit/t3076-clipboard, from desktop 93's branch. First: whether the renderer's list of files works for the clipboard and not only for dragging
- 2027-01-01T16:58Z First code on kit/t3076-clipboard: by reading, the renderer carries a list of files both ways; a trial in a hosted job is next
- 2027-01-01T17:41Z Trial under our compositor in a hosted job: files copied in one instance are read in a second, by key, menu and button; no renderer patch needed so far. Checks for order, refusals and a program of another kind are being run
- 2027-01-01T18:57Z Checks in hosted jobs on both processors pass: files copied in one instance are read in another with real keys, both orders with a program that is not ours, refusals, long and bad lists, a source that never answers; each condition broken on purpose once turned its check red. The full kit run is on the branch head. On macOS reading works; that other apps get the copied files is still being looked at
- 2027-01-01T19:56Z Full kit run on the branch: the jobs that decide it passed, and the clipboard part passed in it on arm64 (x86_64 part seen in a hosted job; the run's x86_64 jobs were still going). On macOS an app reads the pasteboard, but on a hosted runner another program was shown a copy of files as their names in text, with no file URLs: cause not found, not judged
- 2027-01-01T19:56Z checked: An app puts files with a text form on the clipboard, and reads files or text from it for a press or a command being handled, and not at any other time
- 2027-01-01T19:56Z checked: Files copied in one app are pasted in another, in a check with real keys on both processors
- 2027-01-01T19:56Z checked: A menu can say whether there is something to paste without reading it
- 2027-01-01T19:57Z Read by the coordinator at d6ab48f410. The two outside reviews are going. It joins desktop 94 after them and after the attributes of copies (T3079). Not proven: on macOS another program is shown only the names of copied files; to be tried with Finder on the macOS test machine, and it does not hold up the landing
- 2027-01-01T20:01Z The first outside review is read: 19 points, none that lets a program do what it may not. Ten are repaired now, above all this one: if something else is copied while a paste is being read, files of the first copy could come with the text of the second
- 2027-01-01T20:04Z The second outside review is read, 14 points; six are the same as the first one's. New and being repaired: a paste key that is held down while the other app does not answer piled up reads for most of a minute; now there is one read at a time. Both lists are with the agent
- 2027-01-01T20:05Z Goes into desktop 95, with Copy and Paste in Files, the only thing that uses it so far. Desktop 94 does not wait for it
- 2027-01-01T20:31Z Review repairs on the branch: a read is of one copy (read anew when it changes), one read at a time, files given without a text that did not come, one count bounds copy and read. Each has a check that is red without it. On macOS another program is given the copied files: the earlier finding was the check's own fault, which made no files
- 2027-01-01T20:49Z Main merged into the branch; the whole run on both processors is going at 2f85d623e4 (53197513995)
- 2027-01-01T21:31Z The whole run passed on both processors at 2f85d623e4 (53197513995), the clipboard part 17 of 17 on each. Ready for the coordinator
- 2027-01-01T21:32Z Read by the coordinator and taken for desktop 95 at 2f85d623e4. The whole run passed on both processors (53197513995), the clipboard's part 17 of 17 on each
- 2027-01-01T23:23Z done

## Result

On main with desktop 95 (238692235e); its whole run was green on both processors (53209731947). That a copy or a read waits for the app's first window to be drawn is repaired in T3135
