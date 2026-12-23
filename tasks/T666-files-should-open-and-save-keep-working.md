---
id: T666
title: Files — Should Open and Save keep working if the file browser hangs?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T07:08Z
parent: T659
---

## Goal

Quick Look and the native dialogs ship with Files (D508). The choice here is which process should run the dialogs.

Consider attaching a photo in Mail while a Files window has stopped responding. Opening the dialog should leave that window and its saved location alone. The desktop portal still handles access to the confirmed selection. Previewing or cancelling grants no new access.

T659 continues the design with samples while we settle the process boundary.

## Choice

If Files hangs, should another app still be able to open or save a document?

I recommend a separate dialog process shipped with Files. It keeps the browser from blocking a Save dialog in another app. We would measure startup and memory before deciding how long the process stays running.

Using the running Files process would reuse its folder cache and avoid another runtime. If Files stalls, every app waiting on its dialogs would have to wait or cancel.

1. Keep dialogs independent of the Files browser process
2. Run dialogs in the Files browser process
3. Compare both with a working prototype before choosing

Lean: 1

## Answer

- 2026-12-23T07:02Z option 2: Run dialogs in the Files browser process; We'll just need to write a robust app that properly backgrounds the heavy processes and doesn't hang, that's the bar we're aiming for. We'll revisit if we can't reach that.

## Done when

- [x] Record the owner’s choice and its trade-offs. Agree with Kit and OS on what needs to be measured and how to test a stalled file browser.
- [x] Identify a separate implementation check for cold and warm startup, memory, closing the caller and two simultaneous requests.

## Log

- 2026-12-23T07:01Z started
- 2026-12-23T07:01Z OS and Apps recommend a separate chooser process in the Files package. Kit owns the interface and desktop portal backend.
  - T589 measured roughly 94 ms to receive the complete Home frame on a cold start versus 57 ms on a warm reopen in the same process. That was the ordinary Files window on software rendering, including polling time. The dialog cost and extra memory have yet to be measured.
- 2026-12-23T07:01Z asked: If Files hangs, should another app still be able to open or save a document? I recommend a separate dialog process shipped with Files. It keeps the browser from blocking a Save dialog in another app. We would measure startup and memory before deciding how long the process stays running. Using the running Files process would reuse its folder cache and avoid another runtime. If Files stalls, every app waiting on its dialogs would have to wait or cancel. (1: Keep dialogs independent of the Files browser process; 2: Run dialogs in the Files browser process; 3: Compare both with a working prototype before choosing)
- 2026-12-23T07:02Z answered: option 2 (Run dialogs in the Files browser process); We'll just need to write a robust app that properly backgrounds the heavy processes and doesn't hang, that's the bar we're aiming for. We'll revisit if we can't reach that.
- 2026-12-23T07:04Z The owner, 2026-12-23 UTC
  - “Run dialogs in the Files browser process”
  - “We'll just need to write a robust app that properly backgrounds the heavy processes and doesn't hang, that's the bar we're aiming for. We'll revisit if we can't reach that.”
  - Sent to OS and Kit. The portal must cancel pending calls if Files goes away. Blocking work must stay off the UI thread.
- 2026-12-23T07:07Z D509 records the choice, including the possibility that one hung app affects all dialogs. OS and Kit confirmed the failure cases in messages 4010 and 4034. T659 holds the implementation checks.
  - Kit will propose how the desktop portal handles a stalled Files process. The time a person spends choosing a file should not be mistaken for a hang.
- 2026-12-23T07:07Z checked: Record the owner’s choice and its trade-offs. Agree with Kit and OS on what needs to be measured and how to test a stalled file browser.
- 2026-12-23T07:07Z checked: Identify a separate implementation check for cold and warm startup, memory, closing the caller and two simultaneous requests.
- 2026-12-23T07:08Z done

## Result

The owner chose to run Open and Save in Files. D509 landed on main in ae6694c32. Revisit the process design if background work prevents the UI staying responsive.

T659 covers the dialog designs and measurements. Kit and OS will agree on the portal connection separately. No dialog implementation shipped with this decision.
