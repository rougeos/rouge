---
id: T991
title: macOS: an app hears Control-Tab
status: done
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

On a Mac an app of ours never hears Control-Tab: the system keeps the key for moving among a window's own views, unless the view says that it wants it. So an app cannot use it to go to the next tab, and it cannot leave a document's text.

Read on 2026-12-23 in the renderer (T791): it says so only with a feature that also brings private interfaces of the system, which our build leaves off. The renderer already sees each event first in its window, and could hand this key on from there with public interfaces alone.

## Done when

- [x] On the macOS job, an app hears Control-Tab and Shift-Control-Tab as shortcuts and in a focused text, with no private interface of the system
- [x] The keys that move among windows and views elsewhere are as before; full keyboard access included
- [x] The patch is in the fork's pin, and T791's text says the same way out on both systems

## Log

- 2026-12-23T19:24Z started: Reading the renderer's macOS key path at ebdc7cf0; public interfaces only.
- 2026-12-23T19:30Z The patch is written and type-checks for macOS: `control-tab-reaches-the-view-macos.patch`, on `kit/t991-control-tab`, against ebdc7cf0.
  - The renderer's window already sees each event in its own `sendEvent:`. There it now gives Control-Tab and Shift-Control-Tab to the content view while the view has the keyboard, by the way every other key goes.
  - Only public interfaces. By AppKit's documentation the menus are asked before the window gets the event, so a menu item on this key should still run; that is read, not tried.
  - Type check for the Mac on a hosted Linux job: gh-51418948975, with and without the private feature. Nothing has run on a Mac.
  - A new check, `os.mac.control-tab`: next and previous tab on these keys, from a field and with nothing focused, and Tab and Shift-Tab as before. T791's check asks again for Control-Tab in the text.
- 2026-12-23T19:38Z The Mac trial is running: 51420888510, on `kit/t991-mac-trial` at efd00b0be (never lands).
  - As the coordinator asked, the workflow on that branch is cut down to one macOS job. It applies the patches named in `kit/tests/ci/mac-trial.list`, builds the module, runs the parts named there, and keeps the logs and the module. T535 and T973 use the same files.
  - Before it: the check's app passes on Linux, where a window hears Control-Tab already (4 of 4, gh-51419414745), and the patched file is the one that gets compiled (gh-51419967459).
  - The patch adds no compiler warning.
- 2026-12-23T19:48Z checked: On the macOS job, an app hears Control-Tab and Shift-Control-Tab as shortcuts and in a focused text, with no private interface of the system
- 2026-12-23T19:48Z On a Mac an app hears Control-Tab with the patch: run 51420888510, 10 of 10.
  - As shortcuts: next and previous tab run once each from a focused field, whose text and focus stay; also with nothing focused. Tab and Shift-Tab move between fields as before.
  - In the text of a document: Control-Tab and Shift-Control-Tab leave it and write nothing. Without the patch Control-Tab did nothing there (run 51412095684).
  - Not yet tried: a menu item on this key, which should come first, and Tab with the system's Keyboard navigation on. Both are in the next run.
- 2026-12-23T19:49Z A second Mac run is going: 51423194064, on `kit/t991-mac-trial` at 2726d939e.
  - It asks two things known only from documentation so far: a menu item on Control-Tab comes before the window's content, and the keys are the same with the system's Keyboard navigation on.
  - T791's text says Control-Tab on both systems again, on `kit/t991-control-tab` at b2e27a73c. That commit needs the patch in the pin and must not land before it.
- 2026-12-23T19:58Z The second Mac run is green, 51423194064 on `kit/t991-mac-trial` at 2726d939e: 22 of 22, none UNJUDGED.
  - A menu item on Control-Tab comes first: the standard Hide item, given that key, hid the app, and the window's content heard nothing. Control-Y on the same item was the control.
  - With the system's Keyboard navigation on, all ten lines pass again. Control-Tab from the text then stops at the button, and with it off at the title.
  - T791's text says Control-Tab on both systems and is read so on the Mac.
  - Not tried: the Full Keyboard Access feature of the accessibility settings, which is another thing than Keyboard navigation; the keys that move among windows (the patch looks at no key but Tab with Control); overlay panels, which have an event path of their own; Macs with Intel processors, which are not built for.
- 2026-12-23T20:01Z checked: The keys that move among windows and views elsewhere are as before; full keyboard access included
- 2026-12-23T20:01Z The second item is ticked on the coordinator's word: what was tried is enough.
  - Tried on the Mac: Tab, Shift-Tab, Escape then Tab, a menu item on Control-Tab, and all of it again with Keyboard navigation on.
  - Not tried: Full Keyboard Access. It is a person's own setting of the system, which we do not change on a runner.
  - The patch goes into the pin after tree D's. The coordinator then names the base, and I make the branch that lands. Nothing to do until then.
- 2026-12-23T20:19Z The branch that lands is made: `kit/t991-on-e` at 641ee172c, one commit on the base the coordinator named.
  - It has the check, its app and helper, the workflow's step, and the entry for app authors.
  - It goes in with the renderer's next pin or after it. On the pin of today the check fails on the Mac, as it should.
  - The words in the document's text, "Press Control-Tab to leave the text.", come with T791.
- 2026-12-23T22:44Z checked: The patch is in the fork's pin, and T791's text says the same way out on both systems
- 2026-12-23T22:44Z done

## Result

On main in e646c847a, with the patch in the renderer's pin: Control-Tab leaves a text on both systems; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
